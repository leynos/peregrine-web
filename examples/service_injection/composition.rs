//! Composition root and the runnable demonstration.
//!
//! The root is the only module that sees every layer: it builds the store, the
//! application services, the three resource arms, and the enforcer, then
//! invokes every named case against every arm. It returns the observed rows
//! instead of printing, so the executable and the tests share one silent
//! contract.

use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;
use http::HeaderMap;
use http_body_util::Empty;
use peregrine_web::spike::{
    AdmissionRequest,
    Decision,
    DenialReason,
    Identity,
    InvocationOutcome,
    Method,
    PolicyEnforcer,
    RegisteredResource,
    RegistrationError,
    RequestView,
    Resource,
    ResourceRunner,
    adapt_body,
};

use super::{
    application::{
        AnnotationService,
        DynTaskAnnotations,
        DynTaskQueries,
        Task,
        TaskId,
        TaskService,
        TenantId,
        Timestamp,
    },
    http_adapter::{ErasedTasksResource, TasksResource, resource_policy},
    outbound::{FixedClock, MemoryAnnotations, MemoryTasks},
};

/// The fixed instant every demonstrated view reports.
const AS_OF_SECONDS: u64 = 1_700_000_000;

/// The cases the demonstration invokes on every arm.
const CASES: [Case; 6] = [
    Case {
        name: "found",
        principal: Some("acme:ada"),
        path: "/tasks/7",
    },
    Case {
        name: "cross-tenant",
        principal: Some("globex:bob"),
        path: "/tasks/7",
    },
    Case {
        name: "missing",
        principal: Some("acme:ada"),
        path: "/tasks/8",
    },
    Case {
        name: "malformed",
        principal: Some("acme:ada"),
        path: "/tasks/07",
    },
    Case {
        name: "bad-principal",
        principal: Some("acme-ada"),
        path: "/tasks/7",
    },
    Case {
        name: "anonymous",
        principal: None,
        path: "/tasks/7",
    },
];

/// One named request the demonstration invokes on every arm.
#[derive(Clone, Copy, Debug)]
struct Case {
    /// The case name shown in the outcome table.
    name: &'static str,
    /// The principal presented, or `None` for an anonymous request.
    principal: Option<&'static str>,
    /// The request path.
    path: &'static str,
}

/// The normalized observable outcome of one invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArmOutcome {
    /// The runner denied the request before the responder ran.
    Denied(DenialReason),
    /// The resource responded with a status and body.
    Responded(u16, Vec<u8>),
    /// The invocation failed before producing a response.
    Failed(String),
}

impl ArmOutcome {
    /// Renders the status and body cells of one outcome row.
    #[must_use]
    pub fn cells(&self) -> (String, String) {
        match self {
            Self::Denied(reason) => (String::from("denied"), reason.as_str().to_owned()),
            Self::Responded(status, body) => (
                status.to_string(),
                String::from_utf8_lossy(body).into_owned(),
            ),
            Self::Failed(message) => (String::from("failed"), message.clone()),
        }
    }
}

/// One row of the demonstration's outcome table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutcomeRow {
    /// The case the row answers.
    case: &'static str,
    /// The arm that answered.
    arm: &'static str,
    /// What the arm did.
    outcome: ArmOutcome,
}

impl OutcomeRow {
    /// Creates one outcome row.
    #[must_use]
    pub const fn new(case: &'static str, arm: &'static str, outcome: ArmOutcome) -> Self {
        Self { case, arm, outcome }
    }

    /// Returns the case the row answers.
    #[must_use]
    pub const fn case(&self) -> &'static str { self.case }

    /// Returns the arm that answered.
    #[must_use]
    pub const fn arm(&self) -> &'static str { self.arm }

    /// Returns what the arm did.
    #[must_use]
    pub const fn outcome(&self) -> &ArmOutcome { &self.outcome }

    /// Renders the row as `case | arm | status | body`.
    #[must_use]
    pub fn render(&self) -> String {
        let (status, body) = self.outcome.cells();
        format!("{} | {} | {status} | {body}", self.case, self.arm)
    }
}

/// Why the demonstration could not complete.
#[derive(Debug, thiserror::Error)]
pub enum DemonstrationError {
    /// A resource failed to register for the frozen method.
    #[error("the {arm} arm failed to register: {source}")]
    Registration {
        /// The arm whose registration failed.
        arm: &'static str,
        /// The registration failure.
        #[source]
        source: RegistrationError,
    },
    /// Two arms disagreed for one named case.
    #[error(
        "arms disagree for case {case}: {first} produced `{expected}`, {second} produced \
         `{observed}`"
    )]
    Disagreement {
        /// The case the arms were answering.
        case: &'static str,
        /// The first arm compared.
        first: &'static str,
        /// The first arm's rendered outcome.
        expected: String,
        /// The second arm compared.
        second: &'static str,
        /// The second arm's rendered outcome.
        observed: String,
    },
}

/// Builds every arm, invokes every named case, and returns the outcome rows.
///
/// # Errors
///
/// Returns [`DemonstrationError::Registration`] when an arm cannot register,
/// and [`DemonstrationError::Disagreement`] naming the first case where two
/// arms produce different outcomes.
pub async fn demonstrate() -> Result<Vec<OutcomeRow>, DemonstrationError> {
    let runner = ResourceRunner::with_enforcer(Arc::new(PermitAuthenticated));
    let registered = register_arms(&runner)?;
    let mut rows = Vec::new();
    for case in CASES {
        let observed = invoke_every_arm(&runner, &registered, case).await;
        check_agreement(case, &observed)?;
        rows.extend(
            observed
                .into_iter()
                .map(|(arm, outcome)| OutcomeRow::new(case.name, arm, outcome)),
        );
    }
    Ok(rows)
}

/// Builds the store, both service instances, and the three registered arms.
fn register_arms(
    runner: &ResourceRunner,
) -> Result<Vec<(&'static str, RegisteredResource)>, DemonstrationError> {
    let store = Arc::new(sample_store());
    let annotations = Arc::new(AnnotationService::new(Arc::new(sample_annotations())));
    let clock = Arc::new(FixedClock::new(Timestamp::new(AS_OF_SECONDS)));
    let first = Arc::new(TaskService::new(Arc::clone(&store), Arc::clone(&clock)));
    let second = Arc::new(TaskService::new(store, clock));
    // Bind each concrete clone first: the expected erased type would otherwise
    // be pushed into `Arc::clone`'s type parameter, which rejects the concrete
    // argument instead of coercing the value.
    let first_erased: Arc<TaskService<MemoryTasks, FixedClock>> = Arc::clone(&first);
    let erased_first: Arc<dyn DynTaskQueries> = first_erased;
    let erased_second: Arc<dyn DynTaskQueries> = second;
    let resources: Vec<(&'static str, Arc<dyn Resource>)> = vec![
        (
            "G",
            Arc::new(TasksResource::new(
                Arc::clone(&first),
                Arc::clone(&annotations),
                Arc::new(()),
                resource_policy(),
            )),
        ),
        (
            "H",
            Arc::new(TasksResource::new(
                erased_second,
                Arc::clone(&annotations) as Arc<dyn DynTaskAnnotations>,
                Arc::new(()),
                resource_policy(),
            )),
        ),
        (
            "E",
            Arc::new(ErasedTasksResource::new(
                erased_first,
                Arc::clone(&annotations) as Arc<dyn DynTaskAnnotations>,
                Arc::new(()),
                resource_policy(),
            )),
        ),
    ];
    resources
        .into_iter()
        .map(|(arm, resource)| {
            runner
                .register(resource, Method::Get)
                .map(|registration| (arm, registration))
                .map_err(|source| DemonstrationError::Registration { arm, source })
        })
        .collect()
}

/// Builds the annotation counts every arm's store reads.
fn sample_annotations() -> MemoryAnnotations {
    MemoryAnnotations::new([(TaskId::new(7), 3), (TaskId::new(12), 1)])
}

/// Builds the store every arm reads.
fn sample_store() -> MemoryTasks {
    MemoryTasks::new([
        Task::new(TaskId::new(7), TenantId::new("acme"), "Write the plan"),
        Task::new(TaskId::new(12), TenantId::new("globex"), "Foreign task"),
    ])
}

/// Invokes one case on every registered arm.
async fn invoke_every_arm(
    runner: &ResourceRunner,
    registered: &[(&'static str, RegisteredResource)],
    case: Case,
) -> Vec<(&'static str, ArmOutcome)> {
    let mut observed = Vec::new();
    for (arm, registration) in registered {
        let outcome = invoke_case(runner, registration, case).await;
        observed.push((*arm, outcome));
    }
    observed
}

/// Invokes one case on one registered arm.
async fn invoke_case(
    runner: &ResourceRunner,
    registration: &RegisteredResource,
    case: Case,
) -> ArmOutcome {
    let headers = HeaderMap::new();
    let identity = case.principal.map(Identity::new);
    let view = RequestView::new(Method::Get, case.path, &headers, identity.as_ref());
    let mut body = adapt_body(Empty::<Bytes>::new());
    normalize(runner.invoke(registration, view, &mut body).await)
}

/// Normalizes one invocation outcome into the table's observable shape.
fn normalize(outcome: InvocationOutcome) -> ArmOutcome {
    match outcome {
        InvocationOutcome::Responded(draft) => {
            let (status, body) = draft.into_parts();
            ArmOutcome::Responded(status.as_u16(), body.to_vec())
        }
        InvocationOutcome::Denied(reason) => ArmOutcome::Denied(reason),
        InvocationOutcome::MethodNotAllowed(method) => {
            ArmOutcome::Failed(format!("method {} is not allowed", method.as_str()))
        }
        InvocationOutcome::MethodMismatch {
            registered,
            requested,
        } => ArmOutcome::Failed(format!(
            "registered {} but requested {}",
            registered.as_str(),
            requested.as_str()
        )),
        InvocationOutcome::Failed(error) => ArmOutcome::Failed(error.to_string()),
    }
}

/// Checks that every arm produced the same outcome for one case.
fn check_agreement(
    case: Case,
    observed: &[(&'static str, ArmOutcome)],
) -> Result<(), DemonstrationError> {
    let mut arms = observed.iter();
    let Some((first, expected)) = arms.next() else {
        return Ok(());
    };
    for (arm, outcome) in arms {
        if outcome != expected {
            let (expected_status, expected_body) = expected.cells();
            let (observed_status, observed_body) = outcome.cells();
            return Err(DemonstrationError::Disagreement {
                case: case.name,
                first,
                expected: format!("{expected_status} {expected_body}"),
                second: arm,
                observed: format!("{observed_status} {observed_body}"),
            });
        }
    }
    Ok(())
}

/// An enforcer that permits every authenticated principal.
struct PermitAuthenticated;

#[async_trait]
impl PolicyEnforcer for PermitAuthenticated {
    /// Admits every request that reached the hook.
    async fn admit(&self, _request: AdmissionRequest<'_>) -> Decision { Decision::Permit }
}

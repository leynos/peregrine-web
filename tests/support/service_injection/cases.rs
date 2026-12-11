//! Generated cases, the independent oracle, and normalized outcomes.
//!
//! The oracle computes the expected outcome from the generated request and
//! store alone: it re-parses the principal and path with its own grammar,
//! resolves the stored task, and compares the tenant. It never consults the
//! generator's intended class, and it never calls an arm, the application
//! service, or the production path parser. The generators live beside this
//! module so the oracle stays the only thing a property trusts.
//!
//! # Lint scope
//!
//! Several integration binaries include this module through `#[path]`, and each
//! compiles its own copy, so an item that only a sibling binary uses looks
//! unused here. The allowance is confined to this fixture module rather than the
//! whole test crate.

#![allow(
    dead_code,
    reason = "each integration binary includes a different subset of these fixtures"
)]

use std::sync::Arc;

use bytes::Bytes;
use http::HeaderMap;
use http_body_util::Empty;
use peregrine_web::spike::{
    DenialReason,
    Identity,
    InvocationOutcome,
    Method,
    RequestView,
    Resource,
    ResourceRunner,
    adapt_body,
};

use crate::{
    service_injection_fixtures::{ANNOTATION_COUNT, PermitAuthenticated, TEST_NOW, register_get},
    service_injection_specimen::{
        application::{
            AnnotationService,
            DynTaskAnnotations,
            DynTaskQueries,
            Task,
            TaskId,
            TaskService,
            TenantId,
        },
        http_adapter::{ErasedTasksResource, TasksResource, resource_policy},
        outbound::{FixedClock, MemoryAnnotations, MemoryTasks},
    },
};

/// The fixed 403 body the adapter returns for a badly formed principal.
const INVALID_PRINCIPAL: &[u8] = b"invalid principal";

/// The fixed 400 body the adapter returns for a malformed path.
const MALFORMED_PATH: &[u8] = b"malformed task path";

/// The request class a generated case belongs to.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CaseClass {
    /// No identity is presented.
    Anonymous,
    /// The principal does not match `tenant:user`.
    BadPrincipal,
    /// The path does not match `/tasks/<positive decimal>`.
    Malformed,
    /// The caller's tenant owns the requested task.
    Found,
    /// The requested task exists under a different tenant.
    CrossTenant,
    /// No task with the requested identifier exists.
    Missing,
}

/// A malformed path's tagged shape.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MalformedPath {
    /// No identifier follows the separator.
    EmptyId,
    /// The identifier carries a sign.
    Signed,
    /// The identifier has a leading zero.
    LeadingZero,
    /// The identifier contains a non-digit.
    NonDigit,
    /// The path carries an extra segment.
    ExtraSegment,
    /// The identifier has more than 19 digits.
    TooLong,
}

/// A badly formed principal's tagged shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BadPrincipalShape {
    /// No colon separates tenant and user.
    NoColon,
    /// The tenant part is empty.
    EmptyTenant,
    /// The user part is empty.
    EmptyUser,
    /// More than one colon appears.
    ExtraColon,
}

/// One generated stored task.
#[derive(Clone, Debug)]
pub struct GeneratedTask {
    /// The task identifier.
    pub id: u64,
    /// The tenant that owns the task.
    pub tenant: &'static str,
    /// The stored title.
    pub title: &'static str,
}

impl GeneratedTask {
    /// Builds the application task this record describes.
    #[must_use]
    pub fn to_task(&self) -> Task {
        Task::new(TaskId::new(self.id), TenantId::new(self.tenant), self.title)
    }
}

/// One generated store and request.
#[derive(Clone, Debug)]
pub struct GeneratedCase {
    /// The stored tasks, numbered 1 through the collection's length.
    pub tasks: Vec<GeneratedTask>,
    /// The principal presented, or `None` for an anonymous request.
    pub principal: Option<String>,
    /// The request path.
    pub path: String,
    /// The class the generator intended.
    pub class: CaseClass,
    /// The malformed path tag, when the class is [`CaseClass::Malformed`].
    pub malformed: Option<MalformedPath>,
    /// The requested identifier, when the class names one.
    pub requested: Option<u64>,
}

impl GeneratedCase {
    /// Describes the case for assertion messages.
    #[must_use]
    pub fn describe(&self) -> String {
        format!(
            "class={:?} principal={:?} path={}",
            self.class, self.principal, self.path
        )
    }
}

/// A comparison-friendly invocation outcome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Normalized {
    /// The runner denied the request before the responder ran.
    Denied(DenialReason),
    /// The resource responded with a status and body.
    Responded(u16, Vec<u8>),
    /// The invocation failed before producing a response.
    Failed(String),
}

/// Normalizes one invocation outcome.
#[must_use]
pub fn normalize(outcome: InvocationOutcome) -> Normalized {
    match outcome {
        InvocationOutcome::Responded(draft) => {
            let (status, body) = draft.into_parts();
            Normalized::Responded(status.as_u16(), body.to_vec())
        }
        InvocationOutcome::Denied(reason) => Normalized::Denied(reason),
        InvocationOutcome::MethodNotAllowed(method) => {
            Normalized::Failed(format!("method {} is not allowed", method.as_str()))
        }
        InvocationOutcome::MethodMismatch {
            registered,
            requested,
        } => Normalized::Failed(format!(
            "registered {} but requested {}",
            registered.as_str(),
            requested.as_str()
        )),
        InvocationOutcome::Failed(error) => Normalized::Failed(error.to_string()),
    }
}

/// Derives the class from the request and store, independently of the
/// generator's intended class.
#[must_use]
pub fn derived_class(case: &GeneratedCase) -> CaseClass {
    let Some(principal) = case.principal.as_deref() else {
        return CaseClass::Anonymous;
    };
    let Some((tenant, _user)) = parse_principal(principal) else {
        return CaseClass::BadPrincipal;
    };
    let Some(id) = parse_path(&case.path) else {
        return CaseClass::Malformed;
    };
    match case.tasks.iter().find(|task| task.id == id) {
        Some(task) if task.tenant == tenant => CaseClass::Found,
        Some(_) => CaseClass::CrossTenant,
        None => CaseClass::Missing,
    }
}

/// Computes the expected outcome from the generated request and store.
///
/// The oracle re-derives the class, re-parses the request with its own
/// grammar, and resolves the task itself. It never calls an arm, the use case,
/// or the production parsers.
#[must_use]
pub fn oracle(case: &GeneratedCase) -> Normalized {
    match derived_class(case) {
        CaseClass::Anonymous => Normalized::Denied(DenialReason::MissingIdentity),
        CaseClass::BadPrincipal => Normalized::Responded(403, INVALID_PRINCIPAL.to_vec()),
        CaseClass::Malformed => Normalized::Responded(400, MALFORMED_PATH.to_vec()),
        CaseClass::Found => found_response(case),
        CaseClass::CrossTenant | CaseClass::Missing => {
            let Some(id) = parse_path(&case.path) else {
                panic!("a not-found case carries a parseable path");
            };
            Normalized::Responded(404, format!("task {id} not found").into_bytes())
        }
    }
}

/// Builds the expected response for a task the caller's tenant owns.
fn found_response(case: &GeneratedCase) -> Normalized {
    let Some((_tenant, user)) = case.principal.as_deref().and_then(parse_principal) else {
        panic!("a found case presents a parseable principal");
    };
    let Some(id) = parse_path(&case.path) else {
        panic!("a found case carries a parseable path");
    };
    let Some(task) = case.tasks.iter().find(|task| task.id == id) else {
        panic!("a found case stores its requested task");
    };
    Normalized::Responded(
        200,
        format!(
            "task {}: {} (viewed by {user}, as of {TEST_NOW}, {ANNOTATION_COUNT} annotations)",
            task.id, task.title
        )
        .into_bytes(),
    )
}

/// Parses `tenant:user` independently of the production adapter.
fn parse_principal(principal: &str) -> Option<(&str, &str)> {
    let mut parts = principal.split(':');
    let tenant = parts.next()?;
    let user = parts.next()?;
    if tenant.is_empty() || user.is_empty() {
        return None;
    }
    if parts.next().is_some() {
        return None;
    }
    Some((tenant, user))
}

/// Parses `/tasks/<positive decimal>` independently of the production adapter.
fn parse_path(path: &str) -> Option<u64> {
    let digits = path.strip_prefix("/tasks/")?;
    let mut characters = digits.chars();
    let first = characters.next()?;
    if !matches!(first, '1'..='9') {
        return None;
    }
    if digits.len() > 19 || !characters.all(|character| character.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Runs one generated case against all three arms.
pub async fn run_arms(case: &GeneratedCase) -> Vec<Normalized> {
    let store = Arc::new(MemoryTasks::new(
        case.tasks.iter().map(GeneratedTask::to_task),
    ));
    let clock = Arc::new(FixedClock::new(TEST_NOW));
    let first = Arc::new(TaskService::new(Arc::clone(&store), Arc::clone(&clock)));
    let second = Arc::new(TaskService::new(Arc::clone(&store), clock));
    let annotation_store = Arc::new(MemoryAnnotations::new(
        case.tasks
            .iter()
            .map(|task| (TaskId::new(task.id), ANNOTATION_COUNT)),
    ));
    let annotations = Arc::new(AnnotationService::new(annotation_store, store));
    let concrete_annotations: Arc<AnnotationService<MemoryAnnotations, MemoryTasks>> =
        Arc::clone(&annotations);
    let erased_annotations: Arc<dyn DynTaskAnnotations> = concrete_annotations;
    let resources: Vec<Arc<dyn Resource>> = vec![
        Arc::new(TasksResource::new(
            Arc::clone(&first),
            Arc::clone(&annotations),
            Arc::new(()),
            resource_policy(),
        )),
        Arc::new(TasksResource::new(
            second as Arc<dyn DynTaskQueries>,
            Arc::clone(&erased_annotations),
            Arc::new(()),
            resource_policy(),
        )),
        Arc::new(ErasedTasksResource::new(
            first as Arc<dyn DynTaskQueries>,
            erased_annotations,
            Arc::new(()),
            resource_policy(),
        )),
    ];
    let runner = ResourceRunner::with_enforcer(Arc::new(PermitAuthenticated));
    let headers = HeaderMap::new();
    let identity = case.principal.as_deref().map(Identity::new);
    let view = RequestView::new(Method::Get, &case.path, &headers, identity.as_ref());
    let mut observed = Vec::new();
    for resource in resources {
        let registration =
            register_get(&runner, resource).expect("the specimen resource must register");
        let mut body = adapt_body(Empty::<Bytes>::new());
        observed.push(normalize(
            runner.invoke(&registration, view, &mut body).await,
        ));
    }
    observed
}

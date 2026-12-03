//! The inbound HTTP adapter for the service-injection specimen.
//!
//! This module owns the transport-facing concerns: it maps a verified identity
//! to the application context, parses the task path under an explicit grammar,
//! projects application results into response drafts, and declares the shared
//! resource policy. A malformed request is rejected here, before the injected
//! port is called.

pub mod erased_tasks;
pub mod generic_tasks;

use bytes::Bytes;
use http::StatusCode;
use peregrine_web::spike::{Identity, Policy, RequestView, ResponseDraft};

pub use self::{erased_tasks::ErasedTasksResource, generic_tasks::TasksResource};
use super::application::{
    AnnotationError,
    RequestContext,
    TaskError,
    TaskId,
    TaskView,
    TenantId,
    UserId,
};

/// The policy every specimen resource declares for `GET`.
#[must_use]
pub const fn resource_policy() -> Policy { Policy::Authenticated }

/// A request the adapter rejects before reaching the application.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterRejection {
    /// The presented principal is not `tenant:user`.
    BadPrincipal,
    /// The path is not `/tasks/<positive decimal>`.
    MalformedPath,
}

impl AdapterRejection {
    /// Returns the fixed response for this rejection.
    #[must_use]
    pub const fn response(self) -> ResponseDraft {
        match self {
            Self::BadPrincipal => ResponseDraft::new(
                StatusCode::FORBIDDEN,
                Bytes::from_static(b"invalid principal"),
            ),
            Self::MalformedPath => ResponseDraft::new(
                StatusCode::BAD_REQUEST,
                Bytes::from_static(b"malformed task path"),
            ),
        }
    }
}

/// Builds the application context from the verified request identity.
///
/// The principal must be `tenant:user`, with both parts non-empty and no
/// further colon. Any other shape fails closed: the adapter answers 403 and the
/// port is not called.
pub fn application_context(view: RequestView<'_>) -> Result<RequestContext, AdapterRejection> {
    let identity = view.identity().ok_or(AdapterRejection::BadPrincipal)?;
    let (tenant, user) = split_principal(identity)?;
    Ok(RequestContext::new(
        TenantId::new(tenant),
        UserId::new(user),
    ))
}

/// Splits a verified principal into its tenant and user parts.
fn split_principal(identity: &Identity) -> Result<(&str, &str), AdapterRejection> {
    let mut parts = identity.principal().split(':');
    let tenant = parts.next().ok_or(AdapterRejection::BadPrincipal)?;
    let user = parts.next().ok_or(AdapterRejection::BadPrincipal)?;
    if !is_complete_principal(tenant, user, parts.next().is_some()) {
        return Err(AdapterRejection::BadPrincipal);
    }
    Ok((tenant, user))
}

/// Reports whether both principal parts are present and nothing follows them.
const fn is_complete_principal(tenant: &str, user: &str, has_extra: bool) -> bool {
    let both_present = !tenant.is_empty() && !user.is_empty();
    both_present && !has_extra
}

/// Parses the task path under the specimen's explicit grammar.
///
/// The grammar is `/tasks/` followed by `[1-9][0-9]{0,18}`. It is checked here
/// rather than delegated to `u64::from_str`, which also accepts a sign and a
/// leading zero. Every malformed path answers 400 and the port is not called.
pub fn parse_task_path(path: &str) -> Result<TaskId, AdapterRejection> {
    let rest = path
        .strip_prefix("/tasks/")
        .ok_or(AdapterRejection::MalformedPath)?;
    let mut characters = rest.chars();
    let first = characters.next().ok_or(AdapterRejection::MalformedPath)?;
    if !matches!(first, '1'..='9') {
        return Err(AdapterRejection::MalformedPath);
    }
    if rest.chars().count() > 19 || !characters.all(|character| character.is_ascii_digit()) {
        return Err(AdapterRejection::MalformedPath);
    }
    rest.parse::<u64>()
        .map(TaskId::new)
        .map_err(|_error| AdapterRejection::MalformedPath)
}

/// Projects one use-case result into a response draft.
///
/// A missing task and a task owned by another tenant both answer 404 with the
/// same body, which names only the identifier the caller requested. A store
/// outage answers 503 instead of disguising the failure as absence. The
/// annotation count is only rendered for a task the caller can see.
#[must_use]
pub fn project(
    id: TaskId,
    result: Result<TaskView, TaskError>,
    count: Result<u32, AnnotationError>,
) -> ResponseDraft {
    match result {
        Ok(view) => match count {
            Ok(annotation_count) => ResponseDraft::ok(Bytes::from(format!(
                "task {}: {} (viewed by {}, as of {}, {} annotations)",
                view.id(),
                view.title(),
                view.viewed_by().as_str(),
                view.as_of(),
                annotation_count,
            ))),
            Err(AnnotationError::NotFound) => missing_task(id),
            Err(AnnotationError::Unavailable) => storage_unavailable(),
        },
        Err(TaskError::NotFound { .. }) => missing_task(id),
        Err(TaskError::Unavailable) => storage_unavailable(),
    }
}

/// Builds the response for a task the caller may not see.
fn missing_task(id: TaskId) -> ResponseDraft {
    ResponseDraft::new(
        StatusCode::NOT_FOUND,
        Bytes::from(format!("task {id} not found")),
    )
}

/// Builds the response for a storage outage.
const fn storage_unavailable() -> ResponseDraft {
    ResponseDraft::new(
        StatusCode::SERVICE_UNAVAILABLE,
        Bytes::from_static(b"storage is unavailable"),
    )
}

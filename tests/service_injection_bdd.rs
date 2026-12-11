//! Behavioural scenarios for concrete and erased service storage.
//!
//! Every step drives the specimen through the real runner and its counting
//! ports, so a scenario cannot pass against a parallel model of admission. The
//! scenarios trace to `REQ-heterogeneous`, `REQ-arm-equivalence`,
//! `INV-deny-before-port`, and `INV-tenant-isolation`.

#[path = "support/service_injection/fixtures.rs"]
mod service_injection_fixtures;
#[path = "support/service_injection/specimen.rs"]
mod service_injection_specimen;

use std::sync::Arc;

use peregrine_web::spike::{DenialReason, InvocationOutcome, ResourceRunner};
use rstest::fixture;
use rstest_bdd_macros::{given, scenario, then, when};
use service_injection_fixtures::{
    CountingArm,
    PermitAuthenticated,
    body_of,
    counting_arms,
    invoke_all,
    sample_store,
    status_and_body,
};
use service_injection_specimen::outbound::MemoryTasks;

/// State accumulated by one scenario while it drives the specimen.
#[derive(Default)]
struct World {
    /// The store the Background builds.
    store: Option<Arc<MemoryTasks>>,
    /// The runner that owns registration and invocation.
    runner: Option<ResourceRunner>,
    /// The registered arms, each with its counting port.
    arms: Vec<CountingArm>,
    /// The outcome of the `When` step for each arm.
    outcomes: Vec<(&'static str, InvocationOutcome)>,
    /// The principal the `When` step presented, when it presented one.
    presented: Option<String>,
}

impl World {
    /// Borrows the installed runner, failing the scenario when it is absent.
    fn runner(&self) -> &ResourceRunner {
        let Some(runner) = self.runner.as_ref() else {
            panic!("the scenario did not install a runner");
        };
        runner
    }
}

/// Provides a fresh world to each scenario.
// `#[rustfmt::skip]` keeps the body on its own line: the `#[fixture]` macro
// wraps an inline single-expression body in an extra block, which rustc reports
// as unused braces under `-D warnings`.
#[fixture]
#[rustfmt::skip]
fn world() -> World {
    World::default()
}

/// Builds the task store where task 7 belongs to tenant `acme`.
#[given("a task store where task 7 belongs to tenant \"acme\"")]
fn task_store(world: &mut World) { world.store = Some(sample_store()); }

/// Registers the three storage shapes over the Background store.
#[given("concrete, generic-over-erased, and erased resources registered together")]
fn resources_registered(world: &mut World) {
    let Some(store) = world.store.clone() else {
        panic!("the scenario did not build a store");
    };
    let runner = ResourceRunner::with_enforcer(Arc::new(PermitAuthenticated));
    world.arms = counting_arms(&runner, &store).expect("the counting arms must register");
    world.runner = Some(runner);
}

/// Invokes every resource with one tenant-qualified principal.
#[when("user \"{user}\" of tenant \"{tenant}\" requests \"{path}\" from each resource")]
async fn user_requests(world: &mut World, user: String, tenant: String, path: String) {
    let principal = format!("{tenant}:{user}");
    world.presented = Some(principal.clone());
    world.outcomes = invoke_all(world.runner(), &world.arms, Some(&principal), &path).await;
}

/// Invokes every resource without presenting an identity.
#[when("an anonymous caller requests \"{path}\" from each resource")]
async fn anonymous_requests(world: &mut World, path: String) {
    world.presented = None;
    world.outcomes = invoke_all(world.runner(), &world.arms, None, &path).await;
}

/// Checks that every resource answered 200 with a body naming task 7.
#[then("every resource responds with status 200 naming task 7")]
fn every_resource_responds_200(world: &World) {
    assert!(
        !world.outcomes.is_empty(),
        "the scenario must invoke at least one resource"
    );
    for (arm, outcome) in &world.outcomes {
        let Some((status, body)) = status_and_body(outcome) else {
            panic!("arm {arm} must respond");
        };
        assert_eq!(status, 200, "arm {arm} must answer 200");
        assert!(
            body.contains("task 7"),
            "arm {arm} must name task 7, got {body}"
        );
    }
}

/// Checks that every resource answered 404.
#[then("every resource responds with status 404")]
fn every_resource_responds_404(world: &World) {
    for (arm, outcome) in &world.outcomes {
        let Some((status, _body)) = status_and_body(outcome) else {
            panic!("arm {arm} must respond");
        };
        assert_eq!(status, 404, "arm {arm} must answer 404");
    }
}

/// Checks that the cross-tenant response has the not-found shape of the
/// response for a missing task.
#[then("the response matches the response for missing task 8")]
async fn response_matches_missing(world: &mut World) {
    let Some(principal) = world.presented.clone() else {
        panic!("the scenario did not present a principal");
    };
    let missing = invoke_all(world.runner(), &world.arms, Some(&principal), "/tasks/8").await;
    for (arm, cross) in &world.outcomes {
        let Some(cross_body) = body_of(cross) else {
            panic!("arm {arm} must respond");
        };
        let Some(missing_body) = missing
            .iter()
            .find(|entry| entry.0 == *arm)
            .and_then(|entry| body_of(&entry.1))
        else {
            panic!("arm {arm} must answer for the missing task");
        };
        assert!(
            cross_body.starts_with("task 7"),
            "arm {arm}'s cross-tenant body must name task 7, got {cross_body}"
        );
        assert!(
            cross_body.ends_with(" not found"),
            "arm {arm}'s cross-tenant body must be a not-found response, got {cross_body}"
        );
        assert!(
            missing_body.starts_with("task 8"),
            "arm {arm}'s missing body must name task 8, got {missing_body}"
        );
        assert!(
            !cross_body.contains("Write the plan"),
            "arm {arm}'s cross-tenant body must not expose the stored title"
        );
    }
}

/// Checks that every invocation was denied for a missing identity.
#[then("every invocation is denied for missing identity")]
fn every_invocation_denied(world: &World) {
    for (arm, outcome) in &world.outcomes {
        assert_eq!(
            outcome.denied(),
            Some(DenialReason::MissingIdentity),
            "arm {arm} must be denied for a missing identity"
        );
    }
}

/// Checks that no injected service was called.
#[then("no injected service has been called")]
fn no_service_called(world: &World) {
    for arm in &world.arms {
        assert_eq!(
            arm.port.calls(),
            0,
            "arm {} must not call its injected service",
            arm.name
        );
    }
}

/// Checks that every resource answered 400.
#[then("every resource responds with status 400")]
fn every_resource_responds_400(world: &World) {
    for (arm, outcome) in &world.outcomes {
        let Some((status, _body)) = status_and_body(outcome) else {
            panic!("arm {arm} must respond");
        };
        assert_eq!(status, 400, "arm {arm} must answer 400");
    }
}

/// Runs the scenario where every storage option answers the same request.
#[scenario(
    path = "tests/features/service_injection.feature",
    name = "Every storage option answers the same protected request"
)]
#[tokio::test(flavor = "current_thread")]
async fn every_storage_option_answers(world: World) { let _ = world; }

/// Runs the scenario where another tenant cannot tell the task exists.
#[scenario(
    path = "tests/features/service_injection.feature",
    name = "Another tenant cannot tell the task exists"
)]
#[tokio::test(flavor = "current_thread")]
async fn another_tenant_cannot_tell(world: World) { let _ = world; }

/// Runs the scenario where an anonymous request never reaches a service.
#[scenario(
    path = "tests/features/service_injection.feature",
    name = "An anonymous request never reaches a service"
)]
#[tokio::test(flavor = "current_thread")]
async fn anonymous_request_never_reaches(world: World) { let _ = world; }

/// Runs the scenario where a malformed path is rejected by the adapter.
#[scenario(
    path = "tests/features/service_injection.feature",
    name = "A malformed path is rejected by the adapter"
)]
#[tokio::test(flavor = "current_thread")]
async fn malformed_path_rejected(world: World) { let _ = world; }

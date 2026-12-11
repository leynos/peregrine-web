//! Injection-identity witnesses for the service-injection specimen.
//!
//! Each arm is registered over its own task store and its own counting ports.
//! A response that carried another arm's title, or a port whose recorded
//! address differed from the fake the resource was constructed with, would
//! expose service identity masquerading as wiring. Arm E is included, and the
//! annotation address is checked separately because `ResourceObservation` has
//! one dependency slot.

#[path = "support/service_injection/fixtures.rs"]
mod service_injection_fixtures;
#[path = "support/service_injection/specimen.rs"]
mod service_injection_specimen;

use std::sync::Arc;

use peregrine_web::spike::{AllocationId, RegisteredResource, Resource, ResourceRunner};
use service_injection_fixtures::{
    CountingAnnotations,
    CountingQueries,
    PermitAuthenticated,
    SAMPLE_TITLE,
    counting_annotations,
    counting_port,
    erased_resource,
    generic_over_erased_resource,
    generic_resource,
    invoke_one,
    register_get,
    sample_store,
    scoped_store,
    status_and_body,
};

/// One registered arm and the facts its assertions need.
struct OwnedArm<'a> {
    /// The arm's name for diagnostics.
    name: &'a str,
    /// The counting task port the arm owns.
    port: &'a Arc<CountingQueries>,
    /// The counting annotation port the arm owns.
    annotations: &'a Arc<CountingAnnotations>,
    /// The registered resource.
    registration: RegisteredResource,
    /// The allocation the resource must keep reporting.
    dependency: AllocationId,
    /// The principal the request presents.
    principal: &'a str,
    /// The title only this arm's store contains.
    expected_title: &'a str,
}

/// Checks that one registered arm answers from its own services and ports.
async fn assert_own_service(runner: &ResourceRunner, owned: &OwnedArm<'_>) {
    let OwnedArm {
        name,
        port,
        annotations,
        registration,
        dependency,
        principal,
        expected_title,
    } = owned;
    let outcome = invoke_one(runner, registration, Some(principal), "/tasks/7").await;
    let Some((status, body)) = status_and_body(&outcome) else {
        panic!("arm {name} must respond");
    };
    assert_eq!(
        status, 200,
        "arm {name} must answer from its own store, got {body}"
    );
    assert!(
        body.contains(expected_title),
        "arm {name} must answer from its own store, got {body}"
    );
    assert_eq!(
        port.calls(),
        1,
        "arm {name} must call its own task port once"
    );
    assert_eq!(
        port.last_address(),
        Arc::as_ptr(*port).cast::<()>().addr(),
        "arm {name} must call the task port it was constructed with"
    );
    assert_eq!(
        annotations.calls(),
        1,
        "arm {name} must call its own annotation port once"
    );
    assert_eq!(
        annotations.last_address(),
        Arc::as_ptr(*annotations).cast::<()>().addr(),
        "arm {name} must call the annotation port it was constructed with"
    );
    assert_eq!(
        registration.resource().observation().dependency,
        *dependency,
        "arm {name} must still report its own dependency after the awaited invoke"
    );
}

/// Checks that each arm answers through the service it was constructed with.
#[tokio::test(flavor = "current_thread")]
async fn each_arm_answers_through_its_own_injected_service() {
    let runner = ResourceRunner::with_enforcer(Arc::new(PermitAuthenticated));
    let stores = [
        sample_store(),
        scoped_store("globex", "Globex plan"),
        scoped_store("initech", "Initech plan"),
    ];
    let ports = stores.each_ref().map(counting_port);
    let annotations = stores.each_ref().map(counting_annotations);
    let [acme_port, globex_port, initech_port] = ports;
    let [acme_annotations, globex_annotations, initech_annotations] = annotations;
    let resources: [Arc<dyn Resource>; 3] = [
        generic_resource(&acme_port, &acme_annotations),
        generic_over_erased_resource(&globex_port, &globex_annotations),
        erased_resource(&initech_port, &initech_annotations),
    ];
    let [acme_resource, globex_resource, initech_resource] = resources;
    let acme_dependency = AllocationId::of(&acme_port);
    let globex_dependency = AllocationId::of(&globex_port);
    let initech_dependency = AllocationId::of(&initech_port);
    let acme_before = acme_resource.observation();
    let globex_before = globex_resource.observation();
    let initech_before = initech_resource.observation();
    let owned = [
        OwnedArm {
            name: "G",
            port: &acme_port,
            annotations: &acme_annotations,
            registration: register_get(&runner, acme_resource)
                .expect("the specimen resource must register"),
            dependency: acme_dependency,
            principal: "acme:ada",
            expected_title: SAMPLE_TITLE,
        },
        OwnedArm {
            name: "H",
            port: &globex_port,
            annotations: &globex_annotations,
            registration: register_get(&runner, globex_resource)
                .expect("the specimen resource must register"),
            dependency: globex_dependency,
            principal: "globex:bob",
            expected_title: "Globex plan",
        },
        OwnedArm {
            name: "E",
            port: &initech_port,
            annotations: &initech_annotations,
            registration: register_get(&runner, initech_resource)
                .expect("the specimen resource must register"),
            dependency: initech_dependency,
            principal: "initech:carol",
            expected_title: "Initech plan",
        },
    ];
    for (name, before, dependency) in [
        ("G", acme_before, acme_dependency),
        ("H", globex_before, globex_dependency),
        ("E", initech_before, initech_dependency),
    ] {
        assert_eq!(
            before.dependency, dependency,
            "arm {name} must report its own dependency before registration"
        );
    }
    for arm in &owned {
        assert_own_service(&runner, arm).await;
    }
}

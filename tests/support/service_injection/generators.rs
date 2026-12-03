//! Strategies that generate one store, principal, and path per case class.
//!
//! The class is drawn first, then the details are built for that class, so
//! every class is reachable without filtering. The coverage witness samples the
//! same strategy with a deterministic random source and counts the classes it
//! observed.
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

use proptest::{
    prelude::*,
    strategy::ValueTree,
    test_runner::{Config, RngAlgorithm, TestRng, TestRunner},
};

use crate::service_injection_cases::{
    BadPrincipalShape,
    CaseClass,
    GeneratedCase,
    GeneratedTask,
    MalformedPath,
};

/// The tenants the generator draws from.
const TENANTS: [&str; 3] = ["acme", "globex", "initech"];

/// The titles the generator draws from.
const TITLES: [&str; 4] = [
    "Write the plan",
    "Review the design",
    "Ship the spike",
    "Triage the issue",
];

/// The proptest strategy for one generated case.
pub fn case_strategy() -> impl Strategy<Value = GeneratedCase> {
    store_strategy().prop_flat_map(|tasks| {
        let count = tasks.len();
        (
            0..count,
            0..TENANTS.len(),
            class_strategy(),
            malformed_strategy(),
            bad_principal_strategy(),
        )
            .prop_map(move |(index, tenant_index, class, malformed, shape)| {
                build_case(
                    tasks.clone(),
                    CasePlan {
                        index,
                        tenant_index,
                        class,
                        malformed,
                        shape,
                    },
                )
            })
    })
}

/// Samples the strategy without filtering, for the coverage witness.
///
/// # Panics
///
/// Panics when the strategy cannot produce a value, which would mean the
/// strategy itself is ill-formed.
#[must_use]
pub fn sample_cases(samples: usize) -> Vec<GeneratedCase> {
    let mut runner = TestRunner::new_with_rng(
        Config::default(),
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );
    let strategy = case_strategy();
    let mut cases = Vec::new();
    for _ in 0..samples {
        match strategy.new_tree(&mut runner) {
            Ok(tree) => cases.push(tree.current()),
            Err(error) => panic!("the case strategy must produce a value: {error}"),
        }
    }
    cases
}

/// The proptest strategy for one tenant list entry.
fn tenant_strategy() -> impl Strategy<Value = &'static str> { prop::sample::select(&TENANTS[..]) }

/// The proptest strategy for one title list entry.
fn title_strategy() -> impl Strategy<Value = &'static str> { prop::sample::select(&TITLES[..]) }

/// The proptest strategy for a store of one to eight tasks.
fn store_strategy() -> impl Strategy<Value = Vec<GeneratedTask>> {
    prop::collection::vec((tenant_strategy(), title_strategy()), 1..=8).prop_map(|entries| {
        entries
            .into_iter()
            .zip(1_u64..)
            .map(|((tenant, title), id)| GeneratedTask { id, tenant, title })
            .collect()
    })
}

/// The proptest strategy for one case class.
fn class_strategy() -> impl Strategy<Value = CaseClass> {
    prop_oneof![
        Just(CaseClass::Found),
        Just(CaseClass::CrossTenant),
        Just(CaseClass::Missing),
        Just(CaseClass::Malformed),
        Just(CaseClass::BadPrincipal),
        Just(CaseClass::Anonymous),
    ]
}

/// The proptest strategy for one malformed path tag.
fn malformed_strategy() -> impl Strategy<Value = MalformedPath> {
    prop_oneof![
        Just(MalformedPath::EmptyId),
        Just(MalformedPath::Signed),
        Just(MalformedPath::LeadingZero),
        Just(MalformedPath::NonDigit),
        Just(MalformedPath::ExtraSegment),
        Just(MalformedPath::TooLong),
    ]
}

/// The proptest strategy for one badly formed principal shape.
fn bad_principal_strategy() -> impl Strategy<Value = BadPrincipalShape> {
    prop_oneof![
        Just(BadPrincipalShape::NoColon),
        Just(BadPrincipalShape::EmptyTenant),
        Just(BadPrincipalShape::EmptyUser),
        Just(BadPrincipalShape::ExtraColon),
    ]
}

/// Builds one case from the generated store and class.
/// The choices that select one case within a generated store.
#[derive(Clone, Copy, Debug)]
struct CasePlan {
    /// The index of the selected stored task.
    index: usize,
    /// The tenant index the generator drew.
    tenant_index: usize,
    /// The class to build.
    class: CaseClass,
    /// The malformed path tag to use.
    malformed: MalformedPath,
    /// The badly formed principal shape to use.
    shape: BadPrincipalShape,
}

fn build_case(tasks: Vec<GeneratedTask>, plan: CasePlan) -> GeneratedCase {
    let CasePlan {
        index,
        tenant_index,
        class,
        malformed,
        shape,
    } = plan;
    match class {
        CaseClass::Found => found_case(tasks, index),
        CaseClass::CrossTenant => cross_tenant_case(tasks, index, tenant_index),
        CaseClass::Missing => missing_case(tasks, tenant_index),
        CaseClass::Malformed => malformed_case(tasks, malformed),
        CaseClass::BadPrincipal => bad_principal_case(tasks, shape),
        CaseClass::Anonymous => anonymous_case(tasks),
    }
}

/// Builds a case where the caller's tenant owns the selected task.
fn found_case(tasks: Vec<GeneratedTask>, index: usize) -> GeneratedCase {
    let Some(task) = tasks.get(index).cloned() else {
        panic!("a found case selects a stored task");
    };
    GeneratedCase {
        tasks,
        principal: Some(format!("{}:ada", task.tenant)),
        path: format!("/tasks/{}", task.id),
        class: CaseClass::Found,
        malformed: None,
        requested: Some(task.id),
    }
}

/// Builds a case where the selected task belongs to another tenant.
fn cross_tenant_case(
    tasks: Vec<GeneratedTask>,
    index: usize,
    tenant_index: usize,
) -> GeneratedCase {
    let Some(task) = tasks.get(index).cloned() else {
        panic!("a cross-tenant case selects a stored task");
    };
    let tenant = other_tenant(task.tenant, tenant_index);
    GeneratedCase {
        tasks,
        principal: Some(format!("{tenant}:bob")),
        path: format!("/tasks/{}", task.id),
        class: CaseClass::CrossTenant,
        malformed: None,
        requested: Some(task.id),
    }
}

/// Builds a case where no task has the requested identifier.
fn missing_case(tasks: Vec<GeneratedTask>, tenant_index: usize) -> GeneratedCase {
    let id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
    let Some(tenant) = TENANTS.get(tenant_index).copied() else {
        panic!("a tenant index is in range");
    };
    GeneratedCase {
        tasks,
        principal: Some(format!("{tenant}:carol")),
        path: format!("/tasks/{id}"),
        class: CaseClass::Missing,
        malformed: None,
        requested: Some(id),
    }
}

/// Builds a case with a malformed task path.
fn malformed_case(tasks: Vec<GeneratedTask>, tag: MalformedPath) -> GeneratedCase {
    let id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
    GeneratedCase {
        tasks,
        principal: Some(String::from("acme:ada")),
        path: malformed_path(tag, id),
        class: CaseClass::Malformed,
        malformed: Some(tag),
        requested: None,
    }
}

/// Builds a case whose request shape is the shared default.
fn default_case(
    tasks: Vec<GeneratedTask>,
    principal: Option<String>,
    class: CaseClass,
) -> GeneratedCase {
    GeneratedCase {
        tasks,
        principal,
        path: String::from("/tasks/7"),
        class,
        malformed: None,
        requested: None,
    }
}

/// Builds a case with a badly formed principal.
fn bad_principal_case(tasks: Vec<GeneratedTask>, shape: BadPrincipalShape) -> GeneratedCase {
    default_case(tasks, Some(bad_principal(shape)), CaseClass::BadPrincipal)
}

/// Builds a case with no presented identity.
fn anonymous_case(tasks: Vec<GeneratedTask>) -> GeneratedCase {
    default_case(tasks, None, CaseClass::Anonymous)
}

/// Returns a tenant different from the excluded one.
fn other_tenant(excluded: &str, start: usize) -> &'static str {
    let mut candidates = TENANTS.iter().cycle().skip(start);
    for candidate in &mut candidates {
        if *candidate != excluded {
            return candidate;
        }
    }
    panic!("the tenant list must contain a tenant other than {excluded}");
}

/// Builds a malformed path of the tagged shape.
fn malformed_path(tag: MalformedPath, id: u64) -> String {
    match tag {
        MalformedPath::EmptyId => String::from("/tasks/"),
        MalformedPath::Signed => format!("/tasks/+{id}"),
        MalformedPath::LeadingZero => format!("/tasks/0{id}"),
        MalformedPath::NonDigit => format!("/tasks/{id}x"),
        MalformedPath::ExtraSegment => format!("/tasks/{id}/9"),
        MalformedPath::TooLong => format!("/tasks/1{}", "0".repeat(19)),
    }
}

/// Builds a badly formed principal of the tagged shape.
fn bad_principal(shape: BadPrincipalShape) -> String {
    match shape {
        BadPrincipalShape::NoColon => String::from("acme-ada"),
        BadPrincipalShape::EmptyTenant => String::from(":ada"),
        BadPrincipalShape::EmptyUser => String::from("acme:"),
        BadPrincipalShape::ExtraColon => String::from("acme:ada:extra"),
    }
}

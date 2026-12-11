//! Arm equivalence over generated stores and requests.
//!
//! The property draws a case class first, then a store, principal, and path for
//! that class, and compares each arm's normalized outcome with an independent
//! oracle. The coverage witness samples the same strategy without filtering and
//! shows that every class and every malformed-path tag is reachable.

#[path = "support/service_injection/cases.rs"]
mod service_injection_cases;
#[path = "support/service_injection/fixtures.rs"]
mod service_injection_fixtures;
#[path = "support/service_injection/generators.rs"]
mod service_injection_generators;
#[path = "support/service_injection/specimen.rs"]
mod service_injection_specimen;

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;
use service_injection_cases::{CaseClass, MalformedPath, derived_class, oracle, run_arms};
use service_injection_fixtures::current_thread_runtime;
use service_injection_generators::{case_strategy, sample_cases};

/// The number of generated cases the property runs by default.
const CASES: u32 = 256;

/// The number of samples the coverage witness draws.
const SAMPLES: usize = 1_000;

/// The minimum share of samples each case class must occupy.
const MIN_SHARE_PERCENT: usize = 5;

/// All case classes the generator must reach.
const ALL_CLASSES: [CaseClass; 6] = [
    CaseClass::Anonymous,
    CaseClass::BadPrincipal,
    CaseClass::Malformed,
    CaseClass::Found,
    CaseClass::CrossTenant,
    CaseClass::Missing,
];

/// All malformed path tags the generator must reach.
const ALL_MALFORMED: [MalformedPath; 6] = [
    MalformedPath::EmptyId,
    MalformedPath::Signed,
    MalformedPath::LeadingZero,
    MalformedPath::NonDigit,
    MalformedPath::ExtraSegment,
    MalformedPath::TooLong,
];

proptest! {
    #![proptest_config(ProptestConfig { cases: CASES, ..ProptestConfig::default() })]

    /// Every arm produces the oracle's outcome for every generated case.
    #[test]
    fn every_arm_matches_the_oracle(case in case_strategy()) {
        let runtime = current_thread_runtime().expect("a current-thread runtime must build");
        let observed = runtime.block_on(run_arms(&case));
        let expected = oracle(&case);
        for (index, outcome) in observed.iter().enumerate() {
            prop_assert_eq!(
                outcome,
                &expected,
                "arm {} disagreed for {}",
                index,
                case.describe()
            );
        }
    }
}

/// Checks that every derived case class and malformed tag is reachable.
///
/// The counted class is derived from each generated request and store, not
/// read from the generator's intended class. The derivation is also checked
/// against that intent, so a generator that builds a request of the wrong
/// shape fails here even though the property itself uses the derived class.
#[test]
fn generator_covers_every_class() {
    let cases = sample_cases(SAMPLES);
    let mut counts: BTreeMap<CaseClass, usize> = BTreeMap::new();
    let mut malformed: BTreeSet<MalformedPath> = BTreeSet::new();
    for case in &cases {
        let derived = derived_class(case);
        assert_eq!(
            derived,
            case.class,
            "the generator's intended class must match the class derived from {}",
            case.describe()
        );
        *counts.entry(derived).or_insert(0) += 1;
        if let Some(tag) = case.malformed {
            malformed.insert(tag);
        }
    }
    for class in ALL_CLASSES {
        let count = counts.get(&class).copied().unwrap_or(0);
        assert!(
            count * 100 >= SAMPLES * MIN_SHARE_PERCENT,
            "class {class:?} must appear in at least {MIN_SHARE_PERCENT}% of samples, got {count}"
        );
    }
    for tag in ALL_MALFORMED {
        assert!(
            malformed.contains(&tag),
            "malformed tag {tag:?} must appear in the samples"
        );
    }
}

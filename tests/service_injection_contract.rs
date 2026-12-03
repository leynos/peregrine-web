//! Compile-time service-injection contract for the E1 specimen.
//!
//! Positive fixtures must compile against the spike module while storing an
//! application service in each of the three compared shapes: a concrete
//! service, the erased port reached through a reverse bridge, and an
//! `Arc<dyn Port>` held by a non-generic resource. Negative fixtures must fail
//! for one named bound or dyn-compatibility requirement.
//!
//! The fixtures are evidence in their own right: a reviewed `.stderr` file
//! records which diagnostic the pinned compiler emitted.

/// Runs the reviewed compile-pass and compile-fail fixtures.
#[test]
fn service_injection_contract_holds() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/service_injection/pass/*.rs");
    cases.compile_fail("tests/ui/service_injection/fail/*.rs");
}

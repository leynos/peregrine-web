//! Behavioural scenarios for the dependency baseline contract.
//!
//! Each scenario builds an inline fixture manifest, records the baseline, and
//! runs the contract's full report. The world holds only the fixture text and
//! the rendered report so no scenario can pass against a parallel model.

/// Appends one line to an in-memory manifest.
fn push_line(source: &mut String, line: &str) {
    source.push_str(line);
    source.push('\n');
}

use rstest::fixture;
use rstest_bdd_macros::{given, scenario, then, when};

use super::full_report;

/// State accumulated by one scenario while it builds and checks a manifest.
#[derive(Default)]
struct BaselineWorld {
    /// The manifest table being populated: `dependencies` or `dev-dependencies`.
    table: Option<String>,
    /// Extra declaration entry lines appended to that table.
    entries: Vec<String>,
    /// Extra top-level lines appended after the tables.
    extra: Vec<String>,
    /// Rendered report from the `When` step.
    report: Option<String>,
}

impl BaselineWorld {
    /// Renders the inline manifest text for the contract check.
    fn manifest(&self) -> String {
        let mut source = String::from("[package]\nname = \"fixture\"\n");
        if let Some(table) = &self.table {
            push_line(&mut source, &format!("[{table}]"));
            for entry in &self.entries {
                push_line(&mut source, entry);
            }
        }
        for line in &self.extra {
            push_line(&mut source, line);
        }
        source
    }

    /// Appends one declaration line to the active dependency table.
    fn declaration(&mut self, table: &str, entry: String) {
        self.table = Some(table.to_owned());
        self.entries.push(entry);
    }
}

/// Provides a fresh world to each scenario.
#[fixture]
#[rustfmt::skip]
fn world() -> BaselineWorld {
    BaselineWorld::default()
}

/// Adds one plain requirement declaration to the selected table.
fn add_declaration(world: &mut BaselineWorld, table: &str, crate_name: &str, requirement: &str) {
    world.declaration(table, format!("{crate_name} = \"{requirement}\""));
}

/// Adds one baseline record line for the declaration in the active table.
fn add_record(world: &mut BaselineWorld, table: &str, crate_name: &str, path: &str) {
    world.extra.push(format!(
        "[package.metadata.dependency-baseline.{table}.{crate_name}]"
    ));
    world
        .extra
        .push(format!("purpose = \"Fixture dependency {crate_name}.\""));
    world.extra.push(format!("used-by = [\"{path}\"]"));
}

/// Records a dependency declaration in the fixture manifest.
#[given("a manifest declaring dependency \"{krate}\" with requirement \"{requirement}\"")]
fn declaring_dependency(world: &mut BaselineWorld, krate: String, requirement: String) {
    add_declaration(world, "dependencies", &krate, &requirement);
}

/// Records a development-dependency declaration in the fixture manifest.
#[given("a manifest declaring dev-dependency \"{krate}\" with requirement \"{requirement}\"")]
fn declaring_dev_dependency(world: &mut BaselineWorld, krate: String, requirement: String) {
    add_declaration(world, "dev-dependencies", &krate, &requirement);
}

/// Records an optional dependency declaration in the fixture manifest.
#[given("a manifest declaring dependency \"{krate}\" as optional")]
fn declaring_optional_dependency(world: &mut BaselineWorld, krate: String) {
    world.declaration(
        "dependencies",
        format!("{krate} = {{ version = \"1.12.1\", optional = true }}"),
    );
}

/// Adds a matching baseline record used by one path.
#[given("a baseline record for dependency \"{krate}\" used by \"{path}\"")]
fn recording_dependency(world: &mut BaselineWorld, krate: String, path: String) {
    add_record(world, "dependencies", &krate, &path);
}

/// Deliberately adds no record; the absence is the precondition.
#[given("no baseline record for dev-dependency \"{krate}\"")]
fn no_record_for_dev_dependency(world: &BaselineWorld, krate: String) {
    assert!(
        !world.extra.iter().any(|line| line.contains(&krate)),
        "the scenario must not record dev-dependency {krate}"
    );
}

/// Runs the contract's full report over the fixture manifest.
#[when("the dependency baseline is checked")]
fn checking_baseline(world: &mut BaselineWorld) {
    let report = full_report(&world.manifest());
    world.report = Some(report.render());
}

/// Returns the rendered report, failing when the `When` step did not run.
fn report(world: &BaselineWorld) -> &str {
    world
        .report
        .as_deref()
        .expect("the scenario did not check the baseline")
}

/// Requires an empty report.
#[then("the check passes")]
fn check_passes(world: &BaselineWorld) {
    assert!(
        report(world).is_empty(),
        "the check must pass, got: {}",
        report(world)
    );
}

/// Requires a diagnostic naming the table and crate as unrecorded.
#[then("the check fails naming dev-dependency \"{krate}\" as unrecorded")]
fn check_fails_unrecorded(world: &BaselineWorld, krate: String) {
    let expected = format!("dev-dependencies.{krate}: unrecorded:");
    assert!(
        report(world).contains(&expected),
        "the check must name dev-dependency as unrecorded: {}",
        report(world)
    );
}

/// Requires a caret diagnostic naming the crate and its requirement.
#[then("the check fails naming dependency \"{krate}\" with requirement \"{requirement}\"")]
fn check_fails_non_caret(world: &BaselineWorld, krate: String, requirement: String) {
    let expected = format!("dependencies.{krate}: caret:");
    let rendered = report(world);
    assert!(
        rendered.contains(&expected) && rendered.contains(&requirement),
        "the check must name the dependency and requirement: {rendered}"
    );
}

/// Requires a feature diagnostic citing the design §11 feature matrix.
#[then("the check fails citing the feature-matrix rule in design section 11")]
fn check_fails_feature_matrix(world: &BaselineWorld) {
    let rendered = report(world);
    assert!(
        rendered.contains("dependencies.bytes: features:") && rendered.contains("design §11"),
        "the check must cite the feature-matrix rule in design §11: {rendered}"
    );
}

/// Runs the scenario where a recorded caret dependency passes.
#[scenario(
    path = "tests/features/dependency_baseline.feature",
    name = "A recorded caret dependency passes"
)]
fn recorded_caret_dependency_passes(world: BaselineWorld) { let _ = world; }

/// Runs the scenario where an unrecorded dev-dependency is reported.
#[scenario(
    path = "tests/features/dependency_baseline.feature",
    name = "An unrecorded dependency is reported"
)]
fn unrecorded_dependency_is_reported(world: BaselineWorld) { let _ = world; }

/// Runs the scenario where a non-caret requirement is rejected.
#[scenario(
    path = "tests/features/dependency_baseline.feature",
    name = "A non-caret requirement is rejected"
)]
fn non_caret_requirement_is_rejected(world: BaselineWorld) { let _ = world; }

/// Runs the scenario where an optional dependency requires the feature matrix.
#[scenario(
    path = "tests/features/dependency_baseline.feature",
    name = "An optional dependency requires the feature matrix"
)]
fn optional_dependency_requires_feature_matrix(world: BaselineWorld) { let _ = world; }

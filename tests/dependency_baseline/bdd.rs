//! Behavioural scenarios for the dependency baseline contract.
//!
//! Each scenario builds an inline fixture manifest, records the baseline, and
//! runs the contract's full report. The world holds only the fixture text and
//! the rendered report so no scenario can pass against a parallel model. Step
//! phrases are captured into small domain newtypes so the steps name crate
//! names, requirements, and paths rather than generic strings.

use std::{convert::Infallible, str::FromStr};

use rstest::fixture;
use rstest_bdd_macros::{given, scenario, then, when};

use super::{ManifestRoot, full_report};

/// A crate name captured from a scenario phrase.
#[derive(Clone, Debug)]
struct CrateName(String);

impl CrateName {
    /// Returns the crate name text.
    fn as_str(&self) -> &str { &self.0 }
}

impl FromStr for CrateName {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> { Ok(Self(value.to_owned())) }
}

/// A Cargo requirement captured from a scenario phrase.
#[derive(Clone, Debug)]
struct Requirement(String);

impl Requirement {
    /// Returns the requirement text.
    fn as_str(&self) -> &str { &self.0 }
}

impl FromStr for Requirement {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> { Ok(Self(value.to_owned())) }
}

/// A repository path captured from a scenario phrase.
#[derive(Clone, Debug)]
struct UsedByPath(String);

impl UsedByPath {
    /// Returns the path text.
    fn as_str(&self) -> &str { &self.0 }
}

impl FromStr for UsedByPath {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> { Ok(Self(value.to_owned())) }
}

/// The dependency table a fixture declaration is written into.
#[derive(Clone, Copy, Debug)]
enum Table {
    /// The `[dependencies]` table.
    Dependencies,
    /// The `[dev-dependencies]` table.
    DevDependencies,
}

impl Table {
    /// Returns the manifest table name used in the fixture text.
    const fn as_str(self) -> &'static str {
        match self {
            Self::Dependencies => "dependencies",
            Self::DevDependencies => "dev-dependencies",
        }
    }
}

/// State accumulated by one scenario while it builds and checks a manifest.
#[derive(Default)]
struct BaselineWorld {
    /// The manifest table being populated.
    table: Option<Table>,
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
        let mut lines = vec![
            String::from("[package]"),
            String::from("name = \"fixture\""),
        ];
        if let Some(table) = self.table {
            lines.push(format!("[{}]", table.as_str()));
            lines.extend(self.entries.iter().cloned());
        }
        lines.extend(self.extra.iter().cloned());
        let mut source = lines.join("\n");
        source.push('\n');
        source
    }

    /// Appends a plain requirement declaration to the selected table.
    fn declare(&mut self, table: Table, krate: &CrateName, requirement: &Requirement) {
        self.table = Some(table);
        self.entries
            .push(format!("{} = \"{}\"", krate.as_str(), requirement.as_str()));
    }

    /// Appends an optional dependency declaration to the selected table.
    fn declare_optional(&mut self, table: Table, krate: &CrateName) {
        self.table = Some(table);
        self.entries.push(format!(
            "{} = {{ version = \"1.12.1\", optional = true }}",
            krate.as_str()
        ));
    }

    /// Appends one baseline record writing its lines after the tables.
    fn record(&mut self, table: Table, krate: &CrateName, path: &UsedByPath) {
        self.extra.push(format!(
            "[package.metadata.dependency-baseline.{}.{}]",
            table.as_str(),
            krate.as_str()
        ));
        self.extra.push(format!(
            "purpose = \"Fixture dependency {}.\"",
            krate.as_str()
        ));
        self.extra
            .push(format!("used-by = [\"{}\"]", path.as_str()));
    }
}

/// Provides a fresh world to each scenario.
#[fixture]
#[rustfmt::skip]
fn world() -> BaselineWorld {
    BaselineWorld::default()
}

/// Records a dependency declaration in the fixture manifest.
#[given("a manifest declaring dependency \"{krate}\" with requirement \"{requirement}\"")]
fn declaring_dependency(world: &mut BaselineWorld, krate: CrateName, requirement: Requirement) {
    world.declare(Table::Dependencies, &krate, &requirement);
}

/// Records a development-dependency declaration in the fixture manifest.
#[given("a manifest declaring dev-dependency \"{krate}\" with requirement \"{requirement}\"")]
fn declaring_dev_dependency(world: &mut BaselineWorld, krate: CrateName, requirement: Requirement) {
    world.declare(Table::DevDependencies, &krate, &requirement);
}

/// Records an optional dependency declaration in the fixture manifest.
#[given("a manifest declaring dependency \"{krate}\" as optional")]
fn declaring_optional_dependency(world: &mut BaselineWorld, krate: CrateName) {
    world.declare_optional(Table::Dependencies, &krate);
}

/// Adds a matching baseline record used by one path.
#[given("a baseline record for dependency \"{krate}\" used by \"{path}\"")]
fn recording_dependency(world: &mut BaselineWorld, krate: CrateName, path: UsedByPath) {
    world.record(Table::Dependencies, &krate, &path);
}

/// Deliberately adds no record; the absence is the precondition.
#[given("no baseline record for dev-dependency \"{krate}\"")]
fn no_record_for_dev_dependency(world: &BaselineWorld, krate: CrateName) {
    assert!(
        !world.extra.iter().any(|line| line.contains(krate.as_str())),
        "the scenario must not record dev-dependency {}",
        krate.as_str()
    );
}

/// Runs the contract's full report over the fixture manifest.
#[when("the dependency baseline is checked")]
fn checking_baseline(world: &mut BaselineWorld) {
    let report = full_report(&world.manifest(), &Ok(ManifestRoot::Fixture(&["src"])));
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
fn check_fails_unrecorded(world: &BaselineWorld, krate: CrateName) {
    let expected = format!("dev-dependencies.{}: unrecorded:", krate.as_str());
    assert!(
        report(world).contains(&expected),
        "the check must name dev-dependency as unrecorded: {}",
        report(world)
    );
}

/// Requires a caret diagnostic naming the crate and its requirement.
#[then("the check fails naming dependency \"{krate}\" with requirement \"{requirement}\"")]
fn check_fails_non_caret(world: &BaselineWorld, krate: CrateName, requirement: Requirement) {
    let expected = format!("dependencies.{}: caret:", krate.as_str());
    let rendered = report(world);
    assert!(
        rendered.contains(&expected) && rendered.contains(requirement.as_str()),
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

//! Contract for the maintained dependency and feature baseline.
//!
//! The contract reads the repository manifest, classifies every direct
//! requirement, and checks the in-manifest dependency register. Child modules
//! keep the requirement classifier, manifest extraction, record comparison, and
//! generated property separate so each diagnostic names one rule. The support
//! modules belong to this binary only; a later test that needs manifest
//! parsing moves them to `tests/support/` through a documented change.

#[path = "dependency_baseline/bdd.rs"]
mod bdd;
#[path = "dependency_baseline/manifest.rs"]
mod manifest;
#[path = "dependency_baseline/property.rs"]
mod property;
#[path = "dependency_baseline/records.rs"]
mod records;
#[path = "dependency_baseline/report.rs"]
mod report;
#[path = "dependency_baseline/requirement.rs"]
mod requirement;
#[path = "dependency_baseline/snapshot.rs"]
mod snapshot;

use camino::Utf8Path;
use manifest::{DependencyDecl, parse_manifest, scan_manifest};
use records::{ManifestRoot, record_diagnostics};
use report::{Diagnostic, Report};
use requirement::classify_requirement;
use rstest::{fixture, rstest};

/// The repository manifest text, read from the crate root at compile time.
const MANIFEST: &str = include_str!("../Cargo.toml");

/// The root directory `used-by` paths resolve against.
fn manifest_root() -> &'static Utf8Path { Utf8Path::new(env!("CARGO_MANIFEST_DIR")) }

/// Parses the real repository manifest once per test that needs it.
#[fixture]
fn repository_manifest() -> Result<toml::Table, Diagnostic> {
    parse_manifest("Cargo.toml", MANIFEST)
}

/// Runs every rule against one manifest source and returns the sorted report.
fn full_report(source: &str, root: &Result<ManifestRoot, String>) -> Report {
    let manifest = match parse_manifest("Cargo.toml", source) {
        Ok(manifest) => manifest,
        Err(diagnostic) => return Report::new(vec![diagnostic]),
    };
    let scan = scan_manifest(&manifest);
    let mut diagnostics = scan.diagnostics;
    for decl in &scan.declarations {
        if let Err(violation) = classify_requirement(&decl.requirement) {
            diagnostics.push(Diagnostic::for_crate(
                decl.table.as_str(),
                decl.name.as_str(),
                "caret",
                format!("`{}` {}", decl.requirement, violation),
            ));
        }
    }
    diagnostics.extend(record_diagnostics(&manifest, &scan.declarations, root));
    Report::new(diagnostics)
}

/// Returns the declarations extracted from the real manifest.
fn repository_declarations(manifest: &toml::Table) -> Result<Vec<DependencyDecl>, Diagnostic> {
    let scan = scan_manifest(manifest);
    if let Some(first) = scan.diagnostics.first() {
        return Err(first.clone());
    }
    Ok(scan.declarations)
}

/// Every direct requirement in the real manifest is a full caret requirement.
#[rstest]
fn requirements_are_full_caret(
    repository_manifest: Result<toml::Table, Diagnostic>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest = repository_manifest?;
    let declarations = repository_declarations(&manifest)?;
    if declarations.is_empty() {
        return Err("the repository manifest must declare at least one dependency".into());
    }
    for declaration in &declarations {
        if let Err(violation) = classify_requirement(&declaration.requirement) {
            return Err(format!(
                "{}.{}: requirement `{}` {violation}",
                declaration.table.as_str(),
                declaration.name.as_str(),
                declaration.requirement
            )
            .into());
        }
    }
    Ok(())
}

/// Every declaration in the real manifest uses a reviewed form and table.
#[rstest]
fn declarations_use_reviewed_forms(
    repository_manifest: Result<toml::Table, Diagnostic>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest = repository_manifest?;
    let scan = scan_manifest(&manifest);
    if !scan.diagnostics.is_empty() {
        return Err(format!("unreviewed manifest forms: {:?}", scan.diagnostics).into());
    }
    Ok(())
}

/// The crate declares no Cargo features, optional dependency, or build script.
#[rstest]
fn crate_declares_no_features(
    repository_manifest: Result<toml::Table, Diagnostic>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest = repository_manifest?;
    for table in [
        "features",
        "build-dependencies",
        "patch",
        "replace",
        "target",
    ] {
        if manifest.contains_key(table) {
            return Err(format!("the baseline must not contain a `[{table}]` table").into());
        }
    }
    let scan = scan_manifest(&manifest);
    let diagnostics = scan
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.rule == "features")
        .collect::<Vec<_>>();
    if !diagnostics.is_empty() {
        return Err(format!("feature-surface violations: {diagnostics:?}").into());
    }
    Ok(())
}

/// Every direct declaration has exactly one valid, existing record.
#[rstest]
fn records_match_declarations(
    repository_manifest: Result<toml::Table, Diagnostic>,
) -> Result<(), Box<dyn std::error::Error>> {
    let _manifest = repository_manifest?;
    let report = full_report(MANIFEST, &ManifestRoot::open(manifest_root()));
    if !report.is_empty() {
        return Err(format!(
            "the real manifest must satisfy the baseline contract:\n{}",
            report.render()
        )
        .into());
    }
    Ok(())
}

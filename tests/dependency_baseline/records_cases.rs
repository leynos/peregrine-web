//! Table-driven cases for the in-manifest record checker.
//!
//! This module is the test child of `records.rs`. It drives
//! `record_diagnostics` and the injected `used_by_diagnostics` helper in
//! `records_paths.rs` over inline fixture manifests, so every diagnostic a
//! contributor can meet is pinned by crate, section, and rule: an unrecorded
//! declaration, an orphaned record, a missing or superfluous
//! `feature-rationale`, a malformed record field or record table, an unknown
//! record table, a non-table record or baseline, a `used-by` path the injected
//! check rejects, and an unreadable manifest root. Fixture manifests are parsed
//! and scanned with the `manifest.rs` helpers (`parse_manifest`,
//! `scan_manifest`) before the record checker sees them, and path checks use
//! an explicit inventory unless a case supplies its own root.

use camino::Utf8PathBuf;
use rstest::rstest;

use super::{ManifestRoot, paths::used_by_diagnostics, record_diagnostics};
use crate::{
    manifest::{DependencyTable, parse_manifest, scan_manifest},
    records::RecordRef,
};

/// Runs record checking over a fixture manifest rooted at `root`.
fn diagnostics_with_root(source: &str, root: &Result<ManifestRoot, String>) -> Vec<String> {
    let manifest = parse_manifest("fixture.toml", source).expect("fixture must parse");
    let scan = scan_manifest(&manifest);
    record_diagnostics(&manifest, &scan.declarations, root)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Runs record checking over a fixture manifest with only the declared fixture paths.
fn diagnostics(source: &str) -> Vec<String> {
    diagnostics_with_root(source, &Ok(ManifestRoot::Fixture(&["src", "tests"])))
}

/// A matching record passes.
#[rstest]
#[case::string(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Byte buffers.\"\nused-by = [\"src\"]\n",
    true
)]
#[case::empty_features_with_rationale(
    "bytes = { version = \"1.12.1\", features = [] \
     }\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \"Bytes.\"\nused-by \
     = [\"src\"]\nfeature-rationale = \"The empty feature list is explicit.\"\n",
    true
)]
#[case::missing_record("bytes = \"1.12.1\"\n", false)]
fn recorded_declaration_passes_or_fails(#[case] body: &str, #[case] expected_empty: bool) {
    let source = format!("[package]\nname = \"fixture\"\n[dependencies]\n{body}");
    let found = diagnostics(&source);
    assert_eq!(
        found.is_empty(),
        expected_empty,
        "diagnostics for {body:?}: {found:?}"
    );
    if !expected_empty {
        assert!(
            found
                .iter()
                .any(|line| line.starts_with("dependencies.bytes: unrecorded:")),
            "the diagnostic must name the crate as unrecorded: {found:?}"
        );
    }
}

/// Each record-rule violation is reported with the crate and rule named.
#[rstest]
#[case::orphan(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = \
     [\"src\"]\n[package.metadata.dependency-baseline.dependencies.ghost]\npurpose = \
     \"Ghost.\"\nused-by = [\"src\"]\n",
    "dependencies.ghost: orphan: record names no declared dependency"
)]
#[case::empty_purpose(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"\"\nused-by = [\"src\"]\n",
    "dependencies.bytes: record: purpose must not be empty"
)]
#[case::missing_path(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"no/such/path\"]\n",
    "dependencies.bytes: used-by: path `no/such/path` does not exist"
)]
#[case::missing_rationale(
    "bytes = { version = \"1.12.1\", default-features = false \
     }\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \"Bytes.\"\nused-by \
     = [\"src\"]\n",
    "dependencies.bytes: feature-rationale: customized features require a feature-rationale"
)]
#[case::superfluous_rationale(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"src\"]\nfeature-rationale = \"None needed.\"\n",
    "dependencies.bytes: feature-rationale: feature-rationale is present for a default declaration"
)]
#[case::empty_features_missing_rationale(
    "bytes = { version = \"1.12.1\", features = [] \
     }\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \"Bytes.\"\nused-by \
     = [\"src\"]\n",
    "dependencies.bytes: feature-rationale: customized features require a feature-rationale"
)]
#[case::two_tables_one_record(
    "bytes = \"1.12.1\"\n[dev-dependencies]\nbytes = \
     \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"src\"]\n",
    "dev-dependencies.bytes: unrecorded: declaration has no dependency-baseline record"
)]
#[case::empty_used_by(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = []\n",
    "dependencies.bytes: used-by: used-by must name at least one path"
)]
#[case::scalar_used_by(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = \"src\"\n",
    "dependencies.bytes: form: used-by must be an array of strings"
)]
#[case::integer_purpose(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     1\nused-by = [\"src\"]\n",
    "dependencies.bytes: form: purpose must be a string"
)]
#[case::missing_purpose(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\nused-by = \
     [\"src\"]\n",
    "dependencies.bytes: record: record omits purpose"
)]
#[case::missing_used_by(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\n",
    "dependencies.bytes: record: record omits used-by"
)]
#[case::empty_rationale(
    "bytes = { version = \"1.12.1\", default-features = false \
     }\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \"Bytes.\"\nused-by \
     = [\"src\"]\nfeature-rationale = \"\"\n",
    "dependencies.bytes: feature-rationale: feature-rationale must not be empty"
)]
#[case::integer_rationale(
    "bytes = { version = \"1.12.1\", default-features = false \
     }\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \"Bytes.\"\nused-by \
     = [\"src\"]\nfeature-rationale = 1\n",
    "dependencies.bytes: form: feature-rationale must be a string"
)]
#[case::unreviewed_key(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"src\"]\nowner = \"x\"\n",
    "dependencies.bytes: form: unreviewed record key `owner`"
)]
#[case::unknown_table(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"src\"]\n[package.metadata.dependency-baseline.workspace]\nbytes = { \
     purpose = \"Bytes.\", used-by = [\"src\"] }\n",
    "workspace: form: unknown record table; use dependencies, dev-dependencies, or \
     build-dependencies"
)]
#[case::non_table_record(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies]\nbytes = \"Bytes.\"\n",
    "dependencies.bytes: form: record must be a table"
)]
#[case::non_table_record_table(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline]\ndependencies = \"x\"\n",
    "dependencies: form: record table must be a table of records"
)]
#[case::non_table_baseline(
    "bytes = \"1.12.1\"\n[package.metadata]\ndependency-baseline = \"x\"\n",
    "dependency-baseline: form: must be a table of dependency-table records"
)]
fn each_record_violation_is_reported_with_its_exact_diagnostic(
    #[case] body: &str,
    #[case] expected: &str,
) {
    let source = format!("[package]\nname = \"fixture\"\n[dependencies]\n{body}");
    let found = diagnostics(&source);
    assert!(
        found.iter().any(|line| line == expected),
        "expected the exact diagnostic {expected:?}: {found:?}"
    );
}

/// An invalid record reports its own field error and does not also receive a
/// feature-rationale diagnostic based on the discarded contents.
///
/// The declaration customizes features while the record omits the required
/// rationale, so a checker that continued with the invalid record's contents
/// would report `customized features require a feature-rationale`; the exact
/// diagnostic set proves it stops at the purpose error.
#[test]
fn invalid_record_skips_content_checks() {
    let source = concat!(
        "[package]\n",
        "name = \"fixture\"\n",
        "[dependencies]\n",
        "bytes = { version = \"1.12.1\", default-features = false }\n",
        "[package.metadata.dependency-baseline.dependencies.bytes]\n",
        "purpose = \"\"\n",
        "used-by = [\"src\"]\n",
    );
    let found = diagnostics(source);
    assert_eq!(
        found,
        vec!["dependencies.bytes: record: purpose must not be empty"],
        "an invalid record must report only its own field error"
    );
}

/// The `used-by` check reports only paths the injected existence check rejects,
/// so the helper never needs ambient filesystem access.
#[test]
fn used_by_reports_only_paths_the_injected_check_says_are_missing() {
    let record = RecordRef {
        table: DependencyTable::Dependencies,
        crate_name: "bytes",
    };
    let paths = vec!["src".to_owned(), "missing".to_owned()];
    let exists = |path: &str| Ok(path == "src");
    let found: Vec<String> = used_by_diagnostics(record, &paths, &exists)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        found,
        vec!["dependencies.bytes: used-by: path `missing` does not exist"],
        "only the path the check rejects must be reported"
    );
}

/// A path check that fails keeps the I/O error instead of claiming the path
/// is missing.
#[test]
fn used_by_reports_a_path_check_failure_with_its_error() {
    let record = RecordRef {
        table: DependencyTable::Dependencies,
        crate_name: "bytes",
    };
    let paths = vec!["src".to_owned(), "unreadable".to_owned()];
    let exists = |path: &str| match path {
        "src" => Ok(true),
        _ => Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "permission denied",
        )),
    };
    let found: Vec<String> = used_by_diagnostics(record, &paths, &exists)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        found,
        vec!["dependencies.bytes: used-by: cannot inspect path `unreadable`: permission denied"],
        "an I/O failure must name the path and preserve the error"
    );
    assert!(
        !found.iter().any(|line| line.contains("does not exist")),
        "an I/O failure must not claim the path is missing: {found:?}"
    );
}

/// Every path passing the injected check produces no diagnostic.
#[test]
fn used_by_reports_nothing_when_every_injected_check_passes() {
    let record = RecordRef {
        table: DependencyTable::DevDependencies,
        crate_name: "insta",
    };
    let paths = vec!["tests".to_owned(), "src".to_owned()];
    let exists = |_path: &str| Ok(true);
    let found = used_by_diagnostics(record, &paths, &exists);
    assert!(
        found.is_empty(),
        "all existing paths must produce no diagnostic: {found:?}"
    );
}

/// A manifest root that cannot be opened is reported once, with the I/O
/// error, instead of turning every `used-by` path into a missing path.
#[test]
fn unreadable_manifest_root_is_reported_distinctly() {
    let root = Utf8PathBuf::from(format!(
        "{}/no-such-dependency-baseline-root",
        env!("CARGO_MANIFEST_DIR")
    ));
    assert!(
        !root.exists(),
        "the fixture root must not exist: {}",
        root.as_str()
    );
    let source = concat!(
        "[package]\n",
        "name = \"fixture\"\n",
        "[dependencies]\n",
        "bytes = \"1.12.1\"\n",
        "[package.metadata.dependency-baseline.dependencies.bytes]\n",
        "purpose = \"Bytes.\"\n",
        "used-by = [\"src\", \"tests\"]\n",
    );
    let found = diagnostics_with_root(source, &ManifestRoot::open(&root));
    assert_eq!(
        found.len(),
        1,
        "an unreadable root must produce one diagnostic, not one per path: {found:?}"
    );
    let only = found
        .first()
        .expect("the unreadable root must produce one diagnostic");
    assert!(
        only.starts_with("dependencies.bytes: used-by: cannot open manifest root"),
        "the diagnostic must name the root failure: {found:?}"
    );
    assert!(
        !only.contains("does not exist"),
        "the diagnostic must not claim a path is missing: {found:?}"
    );
}

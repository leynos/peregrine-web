//! Table cases for the records module.

use camino::{Utf8Path, Utf8PathBuf};
use rstest::rstest;

use super::{paths::used_by_diagnostics, record_diagnostics};
use crate::{
    manifest::{DependencyTable, parse_manifest, scan_manifest},
    records::RecordRef,
};

/// Runs record checking over a fixture manifest rooted at `root`.
fn diagnostics_with_root(source: &str, root: &Utf8Path) -> Vec<String> {
    let manifest = parse_manifest("fixture.toml", source).expect("fixture must parse");
    let scan = scan_manifest(&manifest);
    record_diagnostics(&manifest, &scan.declarations, root)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Runs record checking over a fixture manifest rooted at the repository.
fn diagnostics(source: &str) -> Vec<String> {
    diagnostics_with_root(source, Utf8Path::new(env!("CARGO_MANIFEST_DIR")))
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
    "dependencies.ghost: orphan:"
)]
#[case::empty_purpose(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"\"\nused-by = [\"src\"]\n",
    "dependencies.bytes: record:"
)]
#[case::missing_path(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"no/such/path\"]\n",
    "dependencies.bytes: used-by:"
)]
#[case::missing_rationale(
    "bytes = { version = \"1.12.1\", default-features = false \
     }\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \"Bytes.\"\nused-by \
     = [\"src\"]\n",
    "dependencies.bytes: feature-rationale:"
)]
#[case::superfluous_rationale(
    "bytes = \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"src\"]\nfeature-rationale = \"None needed.\"\n",
    "dependencies.bytes: feature-rationale:"
)]
#[case::empty_features_missing_rationale(
    "bytes = { version = \"1.12.1\", features = [] \
     }\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \"Bytes.\"\nused-by \
     = [\"src\"]\n",
    "dependencies.bytes: feature-rationale:"
)]
#[case::two_tables_one_record(
    "bytes = \"1.12.1\"\n[dev-dependencies]\nbytes = \
     \"1.12.1\"\n[package.metadata.dependency-baseline.dependencies.bytes]\npurpose = \
     \"Bytes.\"\nused-by = [\"src\"]\n",
    "dev-dependencies.bytes: unrecorded:"
)]
fn record_violations_name_crate_and_rule(#[case] body: &str, #[case] expected: &str) {
    let source = format!("[package]\nname = \"fixture\"\n[dependencies]\n{body}");
    let found = diagnostics(&source);
    assert!(
        found.iter().any(|line| line.starts_with(expected)),
        "expected a diagnostic starting {expected:?}: {found:?}"
    );
}

/// An invalid record reports its own field error and does not also receive a
/// feature-rationale diagnostic based on the discarded contents.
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
        "feature-rationale = \"Defaults are unused.\"\n",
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
    let found = diagnostics_with_root(source, &root);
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

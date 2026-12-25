//! Table cases for the records module.

use camino::{Utf8Path, Utf8PathBuf};
use rstest::rstest;

use super::record_diagnostics;
use crate::manifest::{parse_manifest, scan_manifest};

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
    assert!(
        found
            .iter()
            .any(|line| line.starts_with("dependencies.bytes: record:")),
        "the empty purpose must be reported: {found:?}"
    );
    assert!(
        !found
            .iter()
            .any(|line| line.starts_with("dependencies.bytes: feature-rationale:")),
        "an invalid record must not produce a feature-rationale diagnostic: {found:?}"
    );
    assert!(
        !found
            .iter()
            .any(|line| line.starts_with("dependencies.bytes: unrecorded:")),
        "a present invalid record must still suppress the unrecorded diagnostic: {found:?}"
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

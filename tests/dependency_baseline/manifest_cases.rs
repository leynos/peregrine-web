//! Table cases for the manifest module.

use rstest::rstest;

use super::{DependencyTable, parse_manifest, scan_manifest};

/// Parses and scans one inline fixture manifest.
fn scan(source: &str) -> super::ManifestScan {
    let manifest = parse_manifest("fixture.toml", source).expect("fixture must parse");
    scan_manifest(&manifest)
}

/// Accepts both reviewed declaration forms.
#[test]
fn accepts_string_and_table_declarations() {
    let scan = scan(
        "[package]\nname = \"fixture\"\n[dependencies]\nbytes = \"1.12.1\"\nhttp = { version = \
         \"1.5.0\", default-features = false, features = [\"std\"] }\n",
    );
    assert!(
        scan.diagnostics.is_empty(),
        "reviewed forms must be accepted: {:?}",
        scan.diagnostics
    );
    assert_eq!(
        scan.declarations.len(),
        2,
        "both declarations must be extracted"
    );
    let bytes = scan.declarations.first().expect("bytes declaration");
    assert!(
        bytes.default_features && !bytes.customizes_features(),
        "a string declaration keeps default features enabled"
    );
    let http = scan.declarations.get(1).expect("http declaration");
    assert!(
        !http.default_features && http.customizes_features(),
        "a table declaration must record its feature customization"
    );
    assert!(
        http.features.contains("std"),
        "the feature list must be extracted: {:?}",
        http.features
    );
}

/// Rejects every unreviewed declaration key with the crate and key named.
#[rstest]
#[case::git("http = { git = \"https://example.invalid/http\" }", "git")]
#[case::path("http = { path = \"../http\" }", "path")]
#[case::package("http = { version = \"1.5.0\", package = \"http-alt\" }", "package")]
#[case::workspace("http = { workspace = true }", "workspace")]
#[case::registry("http = { version = \"1.5.0\", registry = \"other\" }", "registry")]
#[case::obsolete_default(
    "http = { version = \"1.5.0\", default_features = false }",
    "default_features"
)]
#[case::unknown("http = { version = \"1.5.0\", mystery = true }", "mystery")]
#[case::integer("bytes = 1", "table")]
fn rejects_unreviewed_declaration_forms(#[case] entry: &str, #[case] fragment: &str) {
    let source = format!("[package]\nname = \"fixture\"\n[dependencies]\n{entry}\n");
    let scan = scan(&source);
    assert!(
        scan.declarations.is_empty(),
        "a rejected declaration must not be extracted: {:?}",
        scan.declarations
    );
    let rendered = scan
        .diagnostics
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        rendered.contains(fragment) && rendered.contains("form"),
        "the diagnostic must name the form rule and {fragment:?}: {rendered}"
    );
}

/// Applies the `features` rule to both an optional declaration and `[features]`.
#[rstest]
#[case::optional(
    "bytes = { version = \"1.12.1\", optional = true }",
    "dependencies.bytes: features: optional dependencies require the design §11 feature matrix"
)]
#[case::features_table("bytes = \"1.12.1\"\n[features]\ndefault = []", "features: features:")]
fn feature_surface_violations_cite_design_section_11(#[case] body: &str, #[case] expected: &str) {
    let source = format!("[package]\nname = \"fixture\"\n[dependencies]\n{body}\n");
    let scan = scan(&source);
    let rendered = scan
        .diagnostics
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        rendered.contains(expected) && rendered.contains("design §11"),
        "the diagnostic must cite the feature matrix rule: {rendered}"
    );
}

/// Rejects every unreviewed manifest section with a `form` diagnostic.
#[rstest]
#[case::target(
    "[target.'cfg(unix)'.dependencies]\nbytes = \"1.12.1\"\n",
    "target.cfg(unix)"
)]
#[case::patch("[patch.crates-io]\nbytes = { path = \"../bytes\" }\n", "patch: form")]
#[case::replace("[replace]\nbytes = { path = \"../bytes\" }\n", "replace: form")]
fn rejects_unreviewed_manifest_sections(#[case] extra: &str, #[case] expected_fragment: &str) {
    let source = format!("[package]\nname = \"fixture\"\n{extra}");
    let scan = scan(&source);
    let rendered = scan
        .diagnostics
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        rendered.contains(expected_fragment),
        "the diagnostic must contain {expected_fragment:?}: {rendered}"
    );
}

/// Keeps declarations from every dependency table, including build deps.
#[test]
fn reads_all_three_dependency_tables() {
    let scan = scan(
        "[package]\nname = \"fixture\"\n[dependencies]\na = \"1.0.0\"\n[dev-dependencies]\nb = \
         \"1.0.0\"\n[build-dependencies]\nc = \"1.0.0\"\n",
    );
    let tables: Vec<_> = scan.declarations.iter().map(|decl| decl.table).collect();
    assert_eq!(
        tables,
        vec![
            DependencyTable::Dependencies,
            DependencyTable::DevDependencies,
            DependencyTable::BuildDependencies
        ],
        "all three dependency tables must be extracted"
    );
}

/// A parse failure is a diagnostic naming the file, not a panic.
#[test]
fn unparseable_manifest_names_the_file() {
    let error = parse_manifest("Cargo.toml", "[package\n").expect_err("bad TOML fails");
    assert!(
        error.to_string().starts_with("Cargo.toml: unparseable:"),
        "the diagnostic must name the file and rule: {error}"
    );
}

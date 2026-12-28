//! Snapshot of the combined dependency-baseline diagnostic report.
//!
//! The fixture manifest violates every rule once, so the snapshot fixes how
//! the variants read together and in what order. Semantic assertions for each
//! rule live in `manifest.rs`, `requirement.rs`, and `records.rs`; this file
//! only pins the combined report text and the fixture's non-vacuity.

use super::{ManifestRoot, full_report};

/// One inline manifest that breaks each rule once.
const FIXTURE_MANIFEST: &str = concat!(
    "[package]\n",
    "name = \"fixture\"\n",
    "\n",
    "[dependencies]\n",
    "bytes = \"1.12.1\"\n",
    "http = \"~1.5.0\"\n",
    "thiserror = { version = \"2.0.21\", optional = true }\n",
    "blank = \"1.0.0\"\n",
    "pathdep = { path = \"../pathdep\" }\n",
    "\n",
    "[dev-dependencies]\n",
    "missing = \"1.0.0\"\n",
    "proptest = { version = \"1.9.0\", default-features = false }\n",
    "unused = \"1.0.0\"\n",
    "ghostpath = \"1.0.0\"\n",
    "\n",
    "[features]\n",
    "default = []\n",
    "\n",
    "[package.metadata.dependency-baseline.dependencies.bytes]\n",
    "purpose = \"Byte buffers.\"\n",
    "used-by = [\"src\"]\n",
    "\n",
    "[package.metadata.dependency-baseline.dependencies.http]\n",
    "purpose = \"HTTP types.\"\n",
    "used-by = [\"src\"]\n",
    "\n",
    "[package.metadata.dependency-baseline.dependencies.blank]\n",
    "purpose = \"\"\n",
    "used-by = [\"src\"]\n",
    "\n",
    "[package.metadata.dependency-baseline.dependencies.orphan]\n",
    "purpose = \"No declaration.\"\n",
    "used-by = [\"src\"]\n",
    "\n",
    "[package.metadata.dependency-baseline.dev-dependencies.proptest]\n",
    "purpose = \"Property tests.\"\n",
    "used-by = [\"tests\"]\n",
    "\n",
    "[package.metadata.dependency-baseline.dev-dependencies.unused]\n",
    "purpose = \"Default declaration.\"\n",
    "used-by = [\"tests\"]\n",
    "feature-rationale = \"Not needed.\"\n",
    "\n",
    "[package.metadata.dependency-baseline.dev-dependencies.ghostpath]\n",
    "purpose = \"Missing path.\"\n",
    "used-by = [\"missing/path\"]\n",
);

/// The combined report for the fixture reads as recorded.
#[test]
fn combined_report_reads_as_recorded() {
    let report = full_report(
        FIXTURE_MANIFEST,
        &Ok(ManifestRoot::Fixture(&["src", "tests"])),
    );
    assert!(
        !report.is_empty(),
        "the fixture manifest must break at least one rule"
    );
    insta::assert_snapshot!("combined_diagnostics", report.render());
}

/// A path available in this checkout must remain missing in an empty fixture.
#[test]
fn the_fixture_uses_only_its_injected_paths() {
    let source = FIXTURE_MANIFEST.replace("missing/path", "Cargo.toml");
    let report = full_report(&source, &Ok(ManifestRoot::Fixture(&[]))).render();
    assert!(
        report.contains("dev-dependencies.ghostpath: used-by: path `Cargo.toml` does not exist"),
        "the checkout manifest must not leak into the empty inventory: {report}"
    );
}

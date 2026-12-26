//! Contracts for pinned native build tools and LLVM coverage routing.

use std::process::Command;

use camino::Utf8Path;
use cap_std::{ambient_authority, fs_utf8::Dir};

/// Strict YAML parsing shared by the workflow contract tests.
#[path = "support/workflow_yaml.rs"]
mod workflow_yaml;

/// Cargo-deny pin and hosted-installer helpers kept in a child module.
#[path = "build_toolchain_contract/deny.rs"]
mod deny;

/// The pinned nightly must include every development and coverage component.
#[test]
fn toolchain_pins_required_developer_components() {
    let root = open_repository_root();
    let source = root
        .read_to_string("rust-toolchain.toml")
        .expect("read the pinned Rust toolchain");
    let document: toml::Value = toml::from_str(&source).expect("parse the pinned Rust toolchain");
    let components = document
        .get("toolchain")
        .and_then(|toolchain| toolchain.get("components"))
        .and_then(toml::Value::as_array)
        .expect("the toolchain must pin its components");
    for required in [
        "clippy",
        "llvm-tools-preview",
        "rustc-codegen-cranelift-preview",
        "rust-analyzer",
        "rustfmt",
    ] {
        assert!(
            components
                .iter()
                .any(|component| component.as_str() == Some(required)),
            "the toolchain must pin required component {required}"
        );
    }
}

#[test]
fn mold_pin_covers_only_the_supported_native_archive() {
    let root = open_repository_root();
    let checksums = root
        .read_to_string("tools/mold/SHA256SUMS")
        .expect("read the pinned mold archive digest");
    let entries: Vec<_> = checksums.lines().collect();
    assert_eq!(
        entries.len(),
        1,
        "the pin must cover only the supported native target"
    );
    assert!(
        entries
            .first()
            .is_some_and(|entry| entry.ends_with("mold-2.41.0-x86_64-linux.tar.gz")),
        "the mold archive pin must match the native x86_64 installer: {entries:?}"
    );
}

/// The cargo-deny pin is one `SemVer` line, the `deny` preflight accepts only
/// that version, and the hosted installer reads the same file.
#[test]
fn cargo_deny_pin_is_one_version_the_makefile_reads() {
    let root = open_repository_root();
    let version = deny::cargo_deny_pin(&root);
    let pinned = deny::PinVersion::new(&version);
    deny::assert_deny_preflight(&root, pinned);
    let ci_source = root
        .read_to_string(".github/workflows/ci.yml")
        .expect("read the hosted CI workflow");
    let ci = workflow_yaml::parse_value(&ci_source).expect("parse the hosted CI workflow");
    let installed = deny::ci_deny_installer_command(&ci)
        .expect("the hosted CI workflow must carry the cargo-deny installer");
    let arguments = deny::installer_arguments(&installed, pinned);
    assert_eq!(
        arguments,
        vec![
            "binstall".to_owned(),
            "--no-confirm".to_owned(),
            "--locked".to_owned(),
            format!("cargo-deny@{version}"),
        ],
        "the hosted installer must resolve the pin file to the pinned cargo-deny version"
    );
    let mutated_arguments =
        deny::installer_arguments(&installed, deny::PinVersion::new("0.0.0-mutation"));
    assert!(
        mutated_arguments.contains(&"cargo-deny@0.0.0-mutation".to_owned()),
        "a changed tools/cargo-deny/VERSION must change the hosted installer argument: \
         {mutated_arguments:?}"
    );
}

/// Opens the repository root through a capability.
fn open_repository_root() -> Dir {
    Dir::open_ambient_dir(
        Utf8Path::new(env!("CARGO_MANIFEST_DIR")),
        ambient_authority(),
    )
    .expect("open the repository root through a capability")
}

/// Assert that Cargo's `config get` output selects the *expected* backend.
fn assert_selected_backend(output: &std::process::Output, expected: &str, label: &str) {
    assert!(
        output.status.success(),
        "Cargo must expose its profile backend: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let selected = String::from_utf8_lossy(&output.stdout);
    assert!(
        selected.contains(&format!("= \"{expected}\"")),
        "Cargo must select {expected} for {label}: {selected}"
    );
}

/// Cargo's effective profile setting changes for the measured route.
///
/// Each call is one chain, with `CARGO_NET_OFFLINE` set: `cargo config get`
/// reads no network, and the estate's nested-cargo rule can see that.
#[test]
fn coverage_overrides_the_effective_dev_backend_to_llvm() {
    let default_backend = Command::new("cargo")
        .args([
            "-Z",
            "unstable-options",
            "config",
            "get",
            "profile.dev.codegen-backend",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("CARGO_NET_OFFLINE", "true")
        .env_remove("CARGO_PROFILE_DEV_CODEGEN_BACKEND")
        .output()
        .expect("read Cargo's selected development backend");
    // The Cranelift selection is disabled, so no backend is configured and Cargo
    // defaults to LLVM. Uncommenting it is a persistent opt-in that needs this
    // contract updated.
    if default_backend.status.success() {
        assert_selected_backend(&default_backend, "llvm", "no override");
    } else {
        let stderr = String::from_utf8_lossy(&default_backend.stderr);
        assert!(
            stderr.contains("is not set"),
            "Cargo must report the development backend as unset, not fail otherwise: {stderr}"
        );
    }

    let llvm_override = Command::new("cargo")
        .args([
            "-Z",
            "unstable-options",
            "config",
            "get",
            "profile.dev.codegen-backend",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_PROFILE_DEV_CODEGEN_BACKEND", "llvm")
        .output()
        .expect("read Cargo's selected development backend");
    assert_selected_backend(&llvm_override, "llvm", "the llvm override");
}

/// Make must keep LLVM selected even when a caller sets its former override.
#[test]
fn make_coverage_cannot_select_cranelift() {
    let output = Command::new("make")
        .args(["-n", "coverage"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("inspect Make coverage routing");
    assert!(output.status.success(), "Make coverage must be inspectable");
    let recipe = String::from_utf8_lossy(&output.stdout);
    assert!(
        recipe.contains("CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm"),
        "Make coverage must explicitly select LLVM: {recipe}"
    );
    let mutated = Command::new("make")
        .args(["-n", "coverage", "COVERAGE_CODEGEN_BACKEND=cranelift"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("inspect a rejected coverage backend override");
    assert!(
        mutated.status.success(),
        "Make coverage must remain inspectable"
    );
    let mutated_recipe = String::from_utf8_lossy(&mutated.stdout);
    assert!(
        mutated_recipe.contains("CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm"),
        "a command-line backend variable must not change coverage: {mutated_recipe}"
    );
    assert!(
        !mutated_recipe.contains("CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift"),
        "coverage must never pass Cranelift to Cargo: {mutated_recipe}"
    );
}

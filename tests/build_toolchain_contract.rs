//! Contracts for pinned native build tools and LLVM coverage routing.

use std::{
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::{
    ambient_authority,
    fs::{Permissions, PermissionsExt},
    fs_utf8::Dir,
};
use serde_json::Value;

/// Strict YAML parsing shared by the workflow contract tests.
#[path = "support/workflow_yaml.rs"]
mod workflow_yaml;

/// Distinguishes scratch deny-pin trees within the test process.
static NEXT_SCRATCH_ID: AtomicUsize = AtomicUsize::new(0);

/// The pinned nightly must include every development and coverage component.
#[test]
fn toolchain_pins_required_developer_components() {
    let root = Dir::open_ambient_dir(
        Utf8Path::new(env!("CARGO_MANIFEST_DIR")),
        ambient_authority(),
    )
    .expect("open the repository root through a capability");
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
    let root = Dir::open_ambient_dir(
        Utf8Path::new(env!("CARGO_MANIFEST_DIR")),
        ambient_authority(),
    )
    .expect("open the repository root through a capability");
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

/// The cargo-deny pin is one `SemVer` line, the `deny` recipe derives its
/// version from that file, and the hosted installer reads the same file.
#[test]
fn cargo_deny_pin_is_one_version_the_makefile_reads() {
    let root = Dir::open_ambient_dir(
        Utf8Path::new(env!("CARGO_MANIFEST_DIR")),
        ambient_authority(),
    )
    .expect("open the repository root through a capability");
    let pin = root
        .read_to_string("tools/cargo-deny/VERSION")
        .expect("read the cargo-deny version pin");
    let lines: Vec<_> = pin.lines().collect();
    assert_eq!(
        lines.len(),
        1,
        "the cargo-deny pin must hold exactly one line: {lines:?}"
    );
    let version = lines.first().copied().unwrap_or_default().trim();
    let parts: Vec<_> = version.split('.').collect();
    assert!(
        parts.len() == 3
            && parts
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())),
        "the cargo-deny pin must be a three-part numeric version: {version:?}"
    );
    let resolved = deny_recipe_with_pin(&root, version);
    assert!(
        resolved.contains(&format!("grep -qx \"cargo-deny {version}\"")),
        "make deny must compare cargo-deny against the pin file: {resolved}"
    );
    let mutated = "0.0.0-mutation";
    let scratch_pin = deny_recipe_with_pin(&root, mutated);
    assert!(
        scratch_pin.contains(&format!("grep -qx \"cargo-deny {mutated}\"")),
        "a changed tools/cargo-deny/VERSION must change the deny preflight: {scratch_pin}"
    );
    let ci_source = root
        .read_to_string(".github/workflows/ci.yml")
        .expect("read the hosted CI workflow");
    let ci = workflow_yaml::parse_value(&ci_source).expect("parse the hosted CI workflow");
    let installed = ci_deny_installer_command(&ci)
        .expect("the hosted CI workflow must carry the cargo-deny installer");
    let arguments = installer_arguments(&installed, version);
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
    let mutated_arguments = installer_arguments(&installed, mutated);
    assert!(
        mutated_arguments.contains(&format!("cargo-deny@{mutated}")),
        "a changed tools/cargo-deny/VERSION must change the hosted installer argument: \
         {mutated_arguments:?}"
    );
}

/// Copies `Makefile` and `tools/cargo-deny/VERSION` into a scratch tree with a
/// substituted pin and returns the dry-run `deny` recipe.
fn deny_recipe_with_pin(root: &Dir, pin: &str) -> String {
    let scratch = ScratchDir::create().expect("create a scratch deny-pin tree");
    scratch
        .directory
        .write(
            "Makefile",
            root.read("Makefile").expect("read the repository Makefile"),
        )
        .expect("write the scratch Makefile");
    scratch
        .directory
        .create_dir_all("tools/cargo-deny")
        .expect("create the scratch pin directory");
    scratch
        .directory
        .write("tools/cargo-deny/VERSION", format!("{pin}\n"))
        .expect("write the scratch cargo-deny pin");
    let output = Command::new("make")
        .args(["-n", "-B", "deny", "CARGO=true"])
        .current_dir(&scratch.path)
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .output()
        .expect("inspect the resolved deny recipe");
    assert!(
        output.status.success(),
        "make -n deny must be inspectable: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("the deny recipe must be UTF-8")
}

/// Runs a workflow installer shell fragment against a recording fake Cargo in
/// a scratch tree whose pin file carries `pin`, and returns the recorded
/// arguments.
fn installer_arguments(script: &str, pin: &str) -> Vec<String> {
    let scratch = ScratchDir::create().expect("create a scratch installer tree");
    scratch
        .directory
        .create_dir_all("tools/cargo-deny")
        .expect("create the scratch pin directory");
    scratch
        .directory
        .write("tools/cargo-deny/VERSION", format!("{pin}\n"))
        .expect("write the scratch cargo-deny pin");
    scratch
        .directory
        .write(
            "cargo",
            "#!/bin/sh\nprintf '%s\\n' \"$*\" > \"$CARGO_LOG\"\n",
        )
        .expect("write the recording fake Cargo");
    scratch
        .directory
        .set_permissions("cargo", Permissions::from_mode(0o700))
        .expect("make the recording fake Cargo executable");
    let log = scratch.path.join("cargo.log");
    let path = format!("{}:/usr/bin:/bin", scratch.path);
    let output = Command::new("bash")
        .args(["-e", "-o", "pipefail", "-c", script])
        .current_dir(&scratch.path)
        .env("PATH", path)
        .env("CARGO_LOG", &log)
        .output()
        .expect("run the hosted installer command in the shell");
    assert!(
        output.status.success(),
        "the hosted installer command must reach Cargo: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    scratch
        .directory
        .read_to_string("cargo.log")
        .expect("read the arguments passed to Cargo")
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// Returns the `run` script of the hosted `Install cargo-deny` step.
fn ci_deny_installer_command(ci: &Value) -> Option<String> {
    let steps = ci
        .get("jobs")?
        .get("build-test")?
        .get("steps")?
        .as_array()?;
    steps.iter().find_map(|step| {
        let name = step.get("name")?.as_str()?;
        (name == "Install cargo-deny")
            .then(|| step.get("run")?.as_str().map(str::to_owned))
            .flatten()
    })
}

/// Owns a scratch directory and removes it when the fixture leaves scope.
struct ScratchDir {
    parent: Dir,
    directory: Dir,
    name: String,
    path: Utf8PathBuf,
}

impl ScratchDir {
    /// Creates an empty scratch directory under the system temporary directory.
    fn create() -> std::io::Result<Self> {
        let root = Utf8PathBuf::from_path_buf(std::env::temp_dir())
            .map_err(|path| std::io::Error::other(format!("non-UTF-8 path: {}", path.display())))?;
        let parent = Dir::open_ambient_dir(&root, ambient_authority())?;
        let name = format!(
            "peregrine-deny-pin-{}-{}",
            std::process::id(),
            NEXT_SCRATCH_ID.fetch_add(1, Ordering::Relaxed)
        );
        parent.create_dir(&name)?;
        let directory = parent.open_dir(&name)?;
        directory.set_permissions(".", Permissions::from_mode(0o700))?;
        Ok(Self {
            parent,
            directory,
            path: root.join(&name),
            name,
        })
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) { drop(self.parent.remove_dir_all(&self.name)); }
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

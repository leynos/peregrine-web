//! Contract tests for the marked fenced examples in `docs/users-guide.md`.
//!
//! The documentation style guide requires every fenced example in a
//! user-facing document to carry a `<!-- tested-example: <identifier> -->`
//! marker and be exercised from the shipped document. These tests load the
//! examples with the shared loader in `tests/support/tested_examples.rs` and
//! run each shipped body against recording stand-in `make` and `cargo`
//! executables in a private scratch tree, so no network access, tool
//! installation, or real build is needed while the documented text itself is
//! what runs.

use std::{
    error::Error,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::{
    ambient_authority,
    fs::{Permissions, PermissionsExt},
    fs_utf8::Dir,
};
use rstest::{fixture, rstest};

/// Shared loader for marked examples in published documents.
#[path = "support/tested_examples.rs"]
mod tested_examples;

/// Loader acceptance and rejection cases kept in a child module.
#[path = "users_guide_examples/loader.rs"]
mod loader;

/// Generated documents checked against the shared loader's contract.
#[path = "users_guide_examples/property.rs"]
mod property;

use tested_examples::{TestedExample, load_marked_examples};

/// The shipped users' guide, loaded at compile time so the test reads the
/// published text rather than a copied fixture.
const USERS_GUIDE: &str = include_str!("../docs/users-guide.md");

/// The real cargo-deny pin the installation examples resolve.
const CARGO_DENY_VERSION: &str = include_str!("../tools/cargo-deny/VERSION");

/// The marked examples that run a documented Cargo example target.
const CARGO_RUN_EXAMPLES: [Example; 2] = [Example::ResourcePolicySpike, Example::ServiceInjection];

/// Distinguishes scratch trees within the test process.
static NEXT_SCRATCH_ID: AtomicUsize = AtomicUsize::new(0);

/// A recording stub Cargo that writes its arguments to `CARGO_TRACE`.
const CARGO_STUB: &str = concat!(
    "#!/bin/sh\n",
    "printf '%s\\n' \"$*\" > \"$CARGO_TRACE\"\n",
    "exit 0\n",
);

/// A recording stub Make that appends each target name to `MAKE_TRACE`.
const MAKE_STUB: &str = concat!(
    "#!/bin/sh\n",
    "printf '%s\\n' \"$*\" >> \"$MAKE_TRACE\"\n",
    "exit 0\n",
);

/// A marked example in the shipped users' guide.
#[derive(Clone, Copy)]
enum Example {
    /// The build-tools installation and preflight commands.
    InstallBuildTools,
    /// The `cargo binstall` route for cargo-deny.
    CargoDenyBinstall,
    /// The `cargo install` route for cargo-deny.
    CargoDenyInstall,
    /// The resource-policy spike example command.
    ResourcePolicySpike,
    /// The service-injection example command.
    ServiceInjection,
}

impl Example {
    /// Returns the stable marker identifier for this example.
    const fn identifier(self) -> &'static str {
        match self {
            Self::InstallBuildTools => "install-build-tools",
            Self::CargoDenyBinstall => "cargo-deny-binstall",
            Self::CargoDenyInstall => "cargo-deny-install",
            Self::ResourcePolicySpike => "resource-policy-spike-example",
            Self::ServiceInjection => "service-injection-example",
        }
    }
}

/// Which stub trace file to read from the scratch tree.
#[derive(Clone, Copy)]
enum TraceFile {
    /// The recording stub Cargo's trace.
    Cargo,
    /// The recording stub Make's trace.
    Make,
}

impl TraceFile {
    /// Returns the trace file's name in the scratch tree.
    const fn name(self) -> &'static str {
        match self {
            Self::Cargo => "cargo-trace",
            Self::Make => "make-trace",
        }
    }
}

/// Owns a scratch directory with stub executables and removes it on drop.
struct ScratchTree {
    /// Ambient parent directory used only to remove the private fixture.
    parent: Dir,
    /// Handle for the private fixture directory.
    directory: Dir,
    /// Unique directory name beneath the temporary directory.
    name: String,
    /// Absolute path of the fixture directory.
    path: Utf8PathBuf,
}

impl ScratchTree {
    /// Creates a scratch tree numbered `id` with stub `cargo` and `make`.
    fn create(id: usize) -> Result<Self, Box<dyn Error>> {
        let root = Utf8PathBuf::from_path_buf(std::env::temp_dir())
            .map_err(|path| std::io::Error::other(format!("non-UTF-8 path: {}", path.display())))?;
        let parent = Dir::open_ambient_dir(&root, ambient_authority())?;
        let name = format!("peregrine-users-guide-{}-{id}", std::process::id());
        parent.create_dir(&name)?;
        let directory = parent.open_dir(&name)?;
        directory.create_dir_all("bin")?;
        directory.create_dir_all("home")?;
        let tree = Self {
            parent,
            directory,
            path: root.join(&name),
            name,
        };
        tree.write_stubs()?;
        Ok(tree)
    }

    /// Writes the recording stub executables under `bin`.
    fn write_stubs(&self) -> Result<(), Box<dyn Error>> {
        for (name, body) in [("bin/cargo", CARGO_STUB), ("bin/make", MAKE_STUB)] {
            self.directory.write(name, body)?;
            self.directory
                .set_permissions(name, Permissions::from_mode(0o700))?;
        }
        Ok(())
    }

    /// Writes `tools/cargo-deny/VERSION` with the given version.
    fn write_pin(&self, version: &str) -> Result<(), Box<dyn Error>> {
        self.directory.create_dir_all("tools/cargo-deny")?;
        self.directory
            .write("tools/cargo-deny/VERSION", format!("{version}\n"))?;
        Ok(())
    }

    /// Runs a shell example body in the given working directory.
    fn run_shell(
        &self,
        example: &TestedExample,
        cwd: &Utf8Path,
        extra_env: &[(&str, &str)],
    ) -> Result<std::process::Output, Box<dyn Error>> {
        let mut command = Command::new("bash");
        command
            .args(["-e", "-o", "pipefail", "-c", &example.body])
            .current_dir(cwd)
            .env_clear()
            .env("PATH", format!("{}/bin:/usr/bin:/bin", self.path))
            .env("HOME", self.path.join("home"))
            .env("CARGO_TRACE", self.path.join("cargo-trace"))
            .env("MAKE_TRACE", self.path.join("make-trace"));
        for (name, value) in extra_env {
            command.env(name, value);
        }
        Ok(command.output()?)
    }

    /// Reads a trace file written by a stub.
    fn trace(&self, file: TraceFile) -> Result<String, Box<dyn Error>> {
        Ok(self
            .directory
            .read_to_string(file.name())?
            .trim()
            .to_owned())
    }
}

impl Drop for ScratchTree {
    fn drop(&mut self) { drop(self.parent.remove_dir_all(&self.name)); }
}

/// Returns the marked example for `example`, when the guide marks it.
fn marked(examples: &[TestedExample], example: Example) -> Option<&TestedExample> {
    let identifier = example.identifier();
    examples
        .iter()
        .find(|candidate| candidate.identifier == identifier)
}

/// Creates fresh private scratch trees for a test that runs examples.
#[derive(Clone, Copy)]
struct ScratchTrees(&'static AtomicUsize);

impl ScratchTrees {
    /// Creates a scratch tree with recording stub executables.
    fn create(self) -> Result<ScratchTree, Box<dyn Error>> {
        ScratchTree::create(self.0.fetch_add(1, Ordering::Relaxed))
    }
}

/// Loads and validates the shipped users'-guide examples once per test.
// `#[rustfmt::skip]` keeps the body on its own line: the `#[fixture]` macro
// wraps an inline single-expression body in an extra block, which rustc reports
// as unused braces under `-D warnings`.
#[fixture]
#[rustfmt::skip]
fn guide_examples() -> Result<Vec<TestedExample>, String> {
    load_marked_examples(USERS_GUIDE)
}

/// Supplies scratch-tree construction to tests that run documented examples.
#[fixture]
#[rustfmt::skip]
fn scratch_trees() -> ScratchTrees {
    ScratchTrees(&NEXT_SCRATCH_ID)
}

/// The guide marks every fence, and the marked set matches the expected list.
#[rstest]
fn the_users_guide_marks_every_fence_with_a_unique_identifier(
    guide_examples: Result<Vec<TestedExample>, String>,
) {
    let examples = guide_examples.expect("every users' guide fence is marked");
    let identifiers: Vec<&str> = examples
        .iter()
        .map(|example| example.identifier.as_str())
        .collect();
    assert_eq!(
        identifiers,
        vec![
            Example::InstallBuildTools.identifier(),
            Example::CargoDenyBinstall.identifier(),
            Example::CargoDenyInstall.identifier(),
            Example::ResourcePolicySpike.identifier(),
            Example::ServiceInjection.identifier(),
        ],
        "the users' guide must mark every shell fence with its stable identifier"
    );
    for example in &examples {
        assert_eq!(
            example.language, "sh",
            "example `{}` must be a shell fence",
            example.identifier
        );
        assert!(
            !example.body.trim().is_empty(),
            "example `{}` must carry a command",
            example.identifier
        );
    }
}

/// The documented build-tool commands reach both Make targets in order.
#[rstest]
fn install_build_tools_example_runs_both_make_targets(
    guide_examples: Result<Vec<TestedExample>, String>,
    scratch_trees: ScratchTrees,
) {
    let examples = guide_examples.expect("every users' guide fence is marked");
    let example = marked(&examples, Example::InstallBuildTools)
        .expect("the users' guide must mark the install-build-tools example");
    let tree = scratch_trees.create().expect("create a scratch tree");
    let output = tree
        .run_shell(example, &tree.path, &[])
        .expect("run the documented example");
    assert!(
        output.status.success(),
        "the build-tool example must succeed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        tree.trace(TraceFile::Make).expect("read the make trace"),
        "install-build-tools\ncheck-build-tools",
        "the documented commands must invoke both Make targets in order"
    );
}

/// Both installation examples read the pin file and honour the prefix default.
#[rstest]
fn cargo_deny_install_examples_resolve_the_pinned_version_and_prefix(
    guide_examples: Result<Vec<TestedExample>, String>,
    scratch_trees: ScratchTrees,
) {
    let examples = guide_examples.expect("every users' guide fence is marked");
    let pinned = CARGO_DENY_VERSION.trim();
    let custom = "/opt/build-tools";
    for example_id in [Example::CargoDenyBinstall, Example::CargoDenyInstall] {
        let example = marked(&examples, example_id)
            .expect("the users' guide must mark both cargo-deny installation examples");
        let identifier = example.identifier.as_str();
        for (version, prefix) in [
            (pinned, None),
            (pinned, Some(custom)),
            ("0.0.0-mutation", Some(custom)),
        ] {
            let tree = scratch_trees.create().expect("create a scratch tree");
            tree.write_pin(version).expect("write the cargo-deny pin");
            let root = prefix.map_or_else(|| tree.path.join("home/.local"), Utf8PathBuf::from);
            let extra: Vec<(&str, &str)> =
                prefix.map_or_else(Vec::new, |value| vec![("BUILD_TOOLS_PREFIX", value)]);
            let output = tree
                .run_shell(example, &tree.path, &extra)
                .expect("run the documented example");
            assert!(
                output.status.success(),
                "example `{identifier}` must succeed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let command = match example_id {
                Example::CargoDenyBinstall => {
                    format!("binstall --no-confirm --locked --root {root} cargo-deny@{version}")
                }
                Example::CargoDenyInstall => {
                    format!("install --locked --root {root} --version ={version} cargo-deny")
                }
                Example::InstallBuildTools
                | Example::ResourcePolicySpike
                | Example::ServiceInjection => {
                    panic!("`{identifier}` is not a cargo-deny installation example")
                }
            };
            assert_eq!(
                tree.trace(TraceFile::Cargo).expect("read the cargo trace"),
                command,
                "example `{identifier}` must pass the pinned version and resolved root"
            );
        }
    }
}

/// The documented `cargo run --example` commands name real example targets.
#[rstest]
fn documented_cargo_run_examples_name_existing_targets(
    guide_examples: Result<Vec<TestedExample>, String>,
    scratch_trees: ScratchTrees,
) {
    let examples = guide_examples.expect("every users' guide fence is marked");
    let repository = Dir::open_ambient_dir(
        Utf8Path::new(env!("CARGO_MANIFEST_DIR")),
        ambient_authority(),
    )
    .expect("open the repository root");
    let repository_path = Utf8Path::new(env!("CARGO_MANIFEST_DIR"));
    for example_id in CARGO_RUN_EXAMPLES {
        let example = marked(&examples, example_id)
            .expect("the users' guide must mark both cargo run examples");
        let identifier = example.identifier.as_str();
        let name = example
            .body
            .trim()
            .strip_prefix("cargo run --example ")
            .expect("the example must run a Cargo example target");
        let tree = scratch_trees.create().expect("create a scratch tree");
        let output = tree
            .run_shell(example, repository_path, &[])
            .expect("run the documented example");
        assert!(
            output.status.success(),
            "example `{identifier}` must succeed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            tree.trace(TraceFile::Cargo).expect("read the cargo trace"),
            format!("run --example {name}"),
            "example `{identifier}` must run the documented Cargo example command"
        );
        let single_file = format!("examples/{name}.rs");
        let directory_manifest = format!("examples/{name}/main.rs");
        let exists = repository
            .try_exists(single_file.as_str())
            .expect("inspect the example source path")
            || repository
                .try_exists(directory_manifest.as_str())
                .expect("inspect the example manifest path");
        assert!(
            exists,
            "the documented example `{name}` must exist as {single_file} or {directory_manifest}"
        );
    }
}

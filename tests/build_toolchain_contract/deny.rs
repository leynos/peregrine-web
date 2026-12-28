//! Cargo-deny pin preflight and hosted-installer contract helpers.
//!
//! `make deny` compares the local `cargo-deny` version with the pin in
//! `tools/cargo-deny/VERSION`, and the hosted CI installer resolves the same
//! file. These helpers run the real `deny` recipe against a recording stub
//! Cargo in a scratch tree (with the real and a substituted pin) and run the
//! hosted installer script against a recording stub, so the contract checks
//! observable exit statuses and recorded calls rather than recipe text.

use std::{
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

use camino::Utf8PathBuf;
use cap_std::{
    ambient_authority,
    fs::{Permissions, PermissionsExt},
    fs_utf8::Dir,
};
use serde_json::Value;

/// Distinguishes scratch deny-pin trees within the test process.
static NEXT_SCRATCH_ID: AtomicUsize = AtomicUsize::new(0);

/// Stub Cargo that records each call and reports `DENY_REPORTED` for
/// `deny --version`; the policy check is stubbed to exit zero.
const DENY_CARGO: &str = concat!(
    "#!/bin/sh\n",
    "printf '%s\\n' \"$*\" >> \"$DENY_TRACE\"\n",
    "case \"$1\" in\n",
    "  fetch) exit 0 ;;\n",
    "  deny)\n",
    "    case \"$2\" in\n",
    "      --version) printf 'cargo-deny %s\\n' \"$DENY_REPORTED\" ;;\n",
    "      --offline) exit 0 ;;\n",
    "      *) exit 1 ;;\n",
    "    esac ;;\n",
    "  *) exit 1 ;;\n",
    "esac\n",
);

/// The outcome of one real `make deny` preflight run against a stub Cargo.
pub(super) struct DenyRun {
    /// Whether the recipe exited successfully.
    pub(super) succeeded: bool,
    /// The recipe's standard error text.
    pub(super) stderr: String,
    /// Each Cargo invocation recorded by the stub.
    pub(super) trace: Vec<String>,
}

/// A cargo-deny version used in the pin file or a stub report.
#[derive(Clone, Copy, Debug)]
pub(super) struct PinVersion<'a>(&'a str);

impl<'a> PinVersion<'a> {
    /// Wraps a cargo-deny version string.
    pub(super) const fn new(version: &'a str) -> Self { Self(version) }

    /// Returns the version text.
    pub(super) const fn as_str(self) -> &'a str { self.0 }
}

/// Reads and validates the single numeric cargo-deny pin version.
pub(super) fn cargo_deny_pin(root: &Dir) -> String {
    let pin = root
        .read_to_string("tools/cargo-deny/VERSION")
        .expect("read the cargo-deny version pin");
    let lines: Vec<_> = pin.lines().collect();
    assert_eq!(
        lines.len(),
        1,
        "the cargo-deny pin must hold exactly one line: {lines:?}"
    );
    let version = lines.first().copied().unwrap_or_default().trim().to_owned();
    let parts: Vec<_> = version.split('.').collect();
    assert!(
        parts.len() == 3
            && parts
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())),
        "the cargo-deny pin must be a three-part numeric version: {version:?}"
    );
    version
}

/// Runs the real `deny` recipe for matching and mismatched versions, including
/// a substituted pin, and requires a mismatch to stop before the policy check.
pub(super) fn assert_deny_preflight(root: &Dir, version: PinVersion<'_>) {
    let mutated = PinVersion::new("0.0.0-mutation");
    let other = PinVersion::new("0.0.0-other");
    for (pin, reported, accepted) in [
        (version, version, true),
        (version, other, false),
        (mutated, mutated, true),
        (mutated, version, false),
    ] {
        let run = deny_preflight(root, pin, reported);
        let pin_text = pin.as_str();
        let reported_text = reported.as_str();
        let label = format!("pin {pin_text} with cargo-deny {reported_text}");
        if accepted {
            assert!(
                run.succeeded,
                "the deny preflight must accept {label}: {}",
                run.stderr
            );
            assert!(
                run.trace
                    .iter()
                    .any(|call| call == "deny --offline --locked check licenses bans sources"),
                "the accepted preflight must run the policy check for {label}: {:?}",
                run.trace
            );
        } else {
            assert!(
                !run.succeeded,
                "the deny preflight must reject {label}: {}",
                run.stderr
            );
            assert!(
                run.stderr
                    .contains(&format!("build-tools: cargo-deny {pin_text} is required")),
                "the rejection must name the pinned version for {label}: {}",
                run.stderr
            );
            assert!(
                !run.trace
                    .iter()
                    .any(|call| call.starts_with("deny --offline")),
                "a rejected preflight must stop before the policy check for {label}: {:?}",
                run.trace
            );
        }
    }
}

/// Runs `make deny` in a scratch tree with pin `pin` and a stub Cargo
/// reporting `reported` from `deny --version`.
fn deny_preflight(root: &Dir, pin: PinVersion<'_>, reported: PinVersion<'_>) -> DenyRun {
    let scratch = ScratchDir::create().expect("create a scratch deny-pin tree");
    scratch
        .directory
        .write(
            "Makefile",
            root.read("Makefile").expect("read the repository Makefile"),
        )
        .expect("write the scratch Makefile");
    write_pin(&scratch.directory, pin);
    scratch
        .directory
        .write("cargo", DENY_CARGO)
        .expect("write the recording stub Cargo");
    scratch
        .directory
        .set_permissions("cargo", Permissions::from_mode(0o700))
        .expect("make the recording stub Cargo executable");
    let trace = scratch.path.join("trace");
    let output = Command::new("make")
        .args(["deny", &format!("CARGO={}", scratch.path.join("cargo"))])
        .current_dir(&scratch.path)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &scratch.path)
        .env("DENY_TRACE", &trace)
        .env("DENY_REPORTED", reported.as_str())
        .output()
        .expect("run the deny preflight with a stub Cargo");
    DenyRun {
        succeeded: output.status.success(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        trace: scratch
            .directory
            .read_to_string("trace")
            .expect("read the stub Cargo trace")
            .lines()
            .map(str::to_owned)
            .collect(),
    }
}

/// Writes the cargo-deny pin file into a scratch tree.
fn write_pin(directory: &Dir, pin: PinVersion<'_>) {
    directory
        .create_dir_all("tools/cargo-deny")
        .expect("create the scratch pin directory");
    directory
        .write("tools/cargo-deny/VERSION", format!("{}\n", pin.as_str()))
        .expect("write the scratch cargo-deny pin");
}

/// Runs a workflow installer shell fragment against a recording fake Cargo in
/// a scratch tree whose pin file carries `pin`, and returns the recorded
/// arguments.
pub(super) fn installer_arguments(script: &str, pin: PinVersion<'_>) -> Vec<String> {
    let scratch = ScratchDir::create().expect("create a scratch installer tree");
    write_pin(&scratch.directory, pin);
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
    let output = Command::new("bash")
        .args(["-e", "-o", "pipefail", "-c", script])
        .current_dir(&scratch.path)
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", scratch.path))
        .env("HOME", &scratch.path)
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
pub(super) fn ci_deny_installer_command(ci: &Value) -> Option<String> {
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

/// Exercise both helpers under an inherited startup file without mutating
/// the environment shared by the rest of the test suite.
#[test]
fn deny_pin_checks_ignore_inherited_bash_startup() {
    let scratch = ScratchDir::create().expect("create isolated Bash startup directory");
    scratch
        .directory
        .write("startup", ": > \"$BASH_ENV.seen\"\nexit 73\n")
        .expect("write hostile startup file");
    let startup = scratch.path.join("startup");
    let control = Command::new("bash")
        .args(["-c", "exit 0"])
        .env("BASH_ENV", &startup)
        .status()
        .expect("run unprotected Bash control");
    assert_eq!(
        control.code(),
        Some(73),
        "the startup file must abort an unprotected shell"
    );

    scratch
        .directory
        .remove_file("startup.seen")
        .expect("unprotected shell must leave a marker");
    let output = Command::new(std::env::current_exe().expect("locate test binary"))
        .args([
            "--exact",
            "cargo_deny_pin_is_one_version_the_makefile_reads",
        ])
        .env("BASH_ENV", startup)
        .output()
        .expect("run isolated deny pin checks");
    assert!(
        !scratch
            .directory
            .try_exists("startup.seen")
            .expect("inspect startup marker"),
        "neither helper may source the inherited startup file"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "both deny helpers must run despite BASH_ENV: {stdout} {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

//! Exact known CI shell scripts, step guards, and environment contracts.
//!
//! This support module is a `#[path]` child of
//! `tests/support/act_workflow_contract.rs`, itself a child of
//! `tests/act_workflow.rs`. It pins each approved hosted CI step's `if`
//! condition, `env`, and `run` script for the committed
//! `.github/workflows/ci.yml`, including the cargo-deny installer and the
//! `make deny` check, so any edited or unknown step is rejected before the
//! workflow contract and the shell-command fixtures run.

use serde_json::Value;

use super::{at, text};

/// Matches each command and conditional to its one approved CI step.
pub(super) fn known_step(item: &Value) -> bool {
    if at(item, &["working-directory"]).is_some() || at(item, &["shell"]).is_some() {
        return false;
    }
    let name = text(item, &["name"]);
    if !valid_step_env(item, name) {
        return false;
    }
    valid_step_condition(item, name) && valid_step_command(item, name)
}

/// Pins each guarded step's textual condition and explicit condition presence.
fn valid_step_condition(item: &Value, name: Option<&str>) -> bool {
    let condition = text(item, &["if"]);
    let expected_condition = match name {
        Some("Install linker prerequisites") => Some("runner.os == 'Linux'"),
        Some(
            "Install cargo-audit"
            | "Setup Python for audit manifest extraction"
            | "Audit dependencies",
        ) => Some("github.actor != 'dependabot[bot]'"),
        Some("Test and Measure Coverage") => Some("env.ACT != 'true'"),
        Some("Test under Act") => Some("env.ACT == 'true'"),
        _ => None,
    };
    condition == expected_condition && at(item, &["if"]).is_some() == expected_condition.is_some()
}

/// Matches known scripts, retaining the textual action fallback for nontext runs.
fn valid_step_command(item: &Value, name: Option<&str>) -> bool {
    let Some(script) = text(item, &["run"]) else {
        return text(item, &["uses"]).is_some();
    };
    let expected = match name {
        Some("Log Rust compiler configuration") => concat!(
            "rustc --version\n",
            "printf 'Base RUSTFLAGS: %s\\n' \"$RUSTFLAGS\""
        ),
        Some("Install linker prerequisites") => concat!(
            "set -euo pipefail\n",
            "export DEBIAN_FRONTEND=noninteractive\n",
            "sudo apt-get update \\\n  && sudo apt-get install --yes --no-install-recommends ",
            "clang lld mold"
        ),
        Some("Install the build standard") => "make install-build-tools",
        Some("Format") => "make check-fmt",
        Some("Check spelling") => "make spelling",
        Some("Install test runner") => "cargo binstall --no-confirm --locked cargo-nextest",
        Some("Install cargo-audit") => "cargo binstall --no-confirm cargo-audit",
        Some("Audit dependencies") => "make audit",
        Some("Install cargo-deny") => {
            "cargo binstall --no-confirm --locked \"cargo-deny@$(cat tools/cargo-deny/VERSION)\""
        }
        Some("Check dependency licences and sources") => "make deny",
        Some("Lint") => "mkdir -p \"$DYLINT_DRIVER_PATH\"\nmake lint",
        Some("Log coverage linker configuration") => concat!(
            "echo \"Coverage linker: clang\"\n",
            "echo \"Coverage RUSTFLAGS: -D warnings -C link-arg=-fuse-ld=lld\"\n",
            "echo \"Coverage CFLAGS: -fuse-ld=lld\"\n",
            "echo \"Coverage LDFLAGS: -fuse-ld=lld\""
        ),
        Some("Test under Act") => "make test",
        _ => return false,
    };
    script.trim_end() == expected
}

/// Requires only the known per-step environment, including explicit LLVM coverage.
fn valid_step_env(item: &Value, name: Option<&str>) -> bool {
    let expected: &[(&str, &str)] = match name {
        Some("Install test runner" | "Install cargo-audit" | "Install cargo-deny") => {
            &[("RUSTFLAGS", "")]
        }
        Some("Lint") => &[(
            "DYLINT_DRIVER_PATH",
            "${{ runner.temp }}/peregrine-whitaker-driver",
        )],
        Some("Test under Act") => &[("WITH_ACT", "0")],
        Some("Test and Measure Coverage") => &[
            ("CARGO_PROFILE_DEV_CODEGEN_BACKEND", "llvm"),
            ("CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER", "clang"),
            ("RUSTFLAGS", "-D warnings -C link-arg=-fuse-ld=lld"),
            ("CFLAGS", "-fuse-ld=lld"),
            ("LDFLAGS", "-fuse-ld=lld"),
        ],
        _ => &[],
    };
    at(item, &["env"])
        .and_then(Value::as_object)
        .map_or(0, serde_json::Map::len)
        == expected.len()
        && expected
            .iter()
            .all(|(key, value)| text(item, &["env", key]) == Some(*value))
}

/// Steps that depend on one another, in the order they must run.
const PROVISIONING_ORDER: [&str; 17] = [
    "Setup Rust",
    "Install linker prerequisites",
    "Install the build standard",
    "Install mdtablefix",
    "Format",
    "Setup uv",
    "Check spelling",
    "Install test runner",
    "Install cargo-audit",
    "Install Whitaker",
    "Audit dependencies",
    "Install cargo-deny",
    "Check dependency licences and sources",
    "Install the YAML lint tools",
    "Lint",
    "Test and Measure Coverage",
    "Test under Act",
];

/// Requires each dependent step exactly once, in strictly increasing position.
pub(super) fn provisioning_in_order(steps: &[Value]) -> bool {
    let mut previous = None;
    PROVISIONING_ORDER.iter().all(|required| {
        let mut found = steps
            .iter()
            .enumerate()
            .filter(|(_, item)| text(item, &["name"]) == Some(*required))
            .map(|(index, _)| index);
        let (Some(position), None) = (found.next(), found.next()) else {
            return false;
        };
        let ordered = previous.is_none_or(|before| before < position);
        previous = Some(position);
        ordered
    })
}

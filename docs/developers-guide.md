# Developer Guide

This guide explains the contributor workflow for the generated Peregrine Web
project.

The [technical design](peregrine-design.md) describes the proposed framework;
[ADR 001](adrs/adr-0001-resource-aware-lifecycle.md) remains proposed. Consult
the [repository layout](repository-layout.md) for file ownership and the
[potential roadmap](roadmap.md) for delivery sequencing. The current library is
a generated stub, so these proposals are not available APIs.

The [compiler ownership experiment](polonius-ownership-experiment.md) records
explicit four-way compiler probes. Its flags are experimental; this proposal
does not change the repository's build settings or consumer requirements.
Implementation must validate downstream and analyser compatibility before
[ADR 002](adrs/adr-0002-compiler-ownership-experiment.md) can be accepted.

The [extension case study](actix-v2a-middleware-case-study.md) and
[ADR 003](adrs/adr-0003-http-integration-boundaries.md) distinguish HTTP
lifecycle integration from application services. Prefer metadata parsers and
response/body helpers for value-level work. Durable mutation completion must
not depend on response hooks. These are proposed internal contracts, not
implemented helpers.

The [hexagonal application case study](hexagonal-application-case-study.md) and
[ADR 004](adrs/adr-0004-application-port-boundaries.md)
define proposed application integration contracts. Construct resource
dependencies explicitly; keep application ports free of framework types, and
permit concrete adapters only at composition roots and their own implementation
boundaries. Examples must separate request middleware from unit-of-work and
application lifespan owners. Boundary checks complement behavioural port tests;
they do not replace them.

The [extension design](pachislot-extension-design.md) and proposed
[ADR 005](adrs/adr-0005-extension-and-upgrade-boundaries.md) separate
correlation policy from propagation adapters and HTTP upgrade from Pachislot
message processing. An upgrade plan must own everything that outlives the HTTP
request. Keep connection and message lifetimes explicit in examples and verify
compatibility against pinned source behaviour before describing it as supported.

## Local Workflow

After rendering a project, initialize version control and stage its files
before running repository gates:

```sh
git init
git add -A
```

The following workflow describes contributor checks and their file-selection
rules.

Use `make all` as the public entrypoint for formatting, linting, tests, and
spelling. It runs these gates one at a time even when invoked with `make -j`.
`make lint` runs `lint-clippy` (rustdoc, then Clippy) before `lint-whitaker`,
also under `make -j`. Whitaker's temporary Dylint driver is built outside the
repository, so the recipe removes inherited compiler and linker overrides
before starting it. Dylint then checks the repository from its root and
discovers `.cargo/config.toml`; that check uses the development backend and
linker defaults. The recipe sends warnings-as-errors to the repository check
through Dylint's `DYLINT_RUSTFLAGS` input.

Cognitive complexity is not gated by Clippy. Clippy's `cognitive_complexity`
scores code after macro expansion, so it counts branching a macro generated,
and neither `Cargo.toml` nor `clippy.toml` enables it. Whitaker's experimental
`macro_aware_cognitive_complexity` gates it at `max_complexity = 9`,
CodeScene's ceiling. `dylint.toml` opts in with
`[whitaker] experimental = ["macro_aware_cognitive_complexity"]`. Fix a finding
by extracting named helpers, never by raising the threshold. A Whitaker suite
installed before the lint existed (v0.2.12 or earlier) does not register it and
silently leaves the gate inactive, so rerun `whitaker-installer` to refresh the
suite after updating a checkout.

`make test` prefers `cargo nextest run` and falls back to `cargo test` only
when cargo-nextest is absent. An installed nextest older than 0.9.100 (the
`nextest-version` in `.config/nextest.toml`) fails `make test` with an upgrade
message, because the fallback would lose the nextest timeouts and test groups.
Those settings bound every test at 300 s, run the `build_toolchain_contract`,
`clippy_lint_contract`, `resource_policy_example_executable`, and
`ownership_contract` binaries (which start a child Cargo) one at a time in the
`nested-cargo-builds` group, and bound the run at 60 minutes. The first three
keep a 600 s allowance. `ownership_contract` runs `trybuild`, whose per-fixture
`cargo --offline` builds queue behind shared compile admission, so it warns
every 60 s without terminating and is bounded only by the run's 60-minute
limit; a build waiting for a compile slot is queued, not hung. The run limit is
a backstop for a hung suite, not a budget for a queued build. `make check-fmt`
verifies Rust formatting with `cargo fmt --all -- --check` and Markdown
formatting via `mdtablefix --check` using the configured selection and
formatting rules. `make fmt` formats Rust with the pinned `rustfmt`, then
applies the Markdown formatter and `markdownlint-cli2 --fix`. `make typecheck`
type-checks without building via `cargo check`. `make audit` derives the Rust
workspace root with `cargo metadata`, logs workspace member manifests, and runs
`cargo audit` once from the workspace root. PR CI skips `make audit` and the
audit-only setup when `github.actor` is `dependabot[bot]`; that keeps
whole-lockfile advisories from blocking unrelated Dependabot PRs while human
PRs retain the audit gate. The compensating control is
`.github/workflows/audit.yml`, which runs weekly and can also be triggered
manually. `make coverage` uses `cargo llvm-cov` with `lld`.

`make check-fmt` checks Git-tracked Markdown and untracked files Git does not
ignore; files need not be staged. Markdown lint covers every matching file. The
spelling gate enumerates files with `git ls-files`, so it checks tracked files
only. Stage new documentation before relying on spelling results.

The first `make spelling` run regenerates the tracked `typos.toml`; commit that
generated file with the change. The gate derives it from the shared dictionary
and `typos.local.toml`, so add repository-specific exceptions to the local
overlay instead of editing generated output.

Every pull request runs the hosted `build-test` job as the authoritative
repository gate. Its Rust test suite includes workflow-structure and command
contract tests: workflow YAML and pins are checked from source, while real Make
recipes and shell scripts run with controlled external executors. These tests
prove invocation shape, configuration, ordering, and failure propagation
without compiling the repository again for each contract.

Table-driven contract regressions use the `rstest` dev dependency with its
optional asynchronous-timeout and crate-renaming features disabled. Private
test-support helpers remain owned by their named contract modules. Workflow
predicates compose event, action-input, and step-policy checks without changing
their YAML acceptance rules. `MakeOptions` applies caller settings and executor
controls after the harness removes baseline child overrides. `RecordCursor`
belongs only to the Act Make record parser and preserves its existing NUL field
protocol. `RecordInput` and its cases model emitter-compatible test records;
they remain private to the parser suite and are not runtime invocation types.
`RequiredJobFieldCase` keeps malformed workflow values and their expected
rejection reasons together inside the hosted route suite. The shared Rust
build-routing expectation and unset-environment assertions are limited to
driver and configuration probes and their regression tests; each boundary owns
its variable names and diagnostics. `GateProbe` composes private executor setup
followed by caller-environment setup, with no general Make harness API. The
installer loopback server helpers are private to the installer integration test
and compose connection acceptance, request reading, path validation, and
response writing. These helpers do not form cross-suite frameworks. The private
`step_text` helper is limited to named CI workflow step text lookup for
`valid_ci_commands` and `valid_coverage_route`; it is not a general validator.

Workflow and Make contract tests parse YAML with the `serde-saphyr` dev
dependency, declared with `default-features = false` and only the `deserialize`
and `serialize` features. The shared `workflow_yaml` test-support parser enables
`strict_booleans`, so only YAML 1.2 core-schema spellings become booleans:
unquoted `off`, `yes`, and `no` remain text and cannot satisfy an action-input
contract that expects `"false"` or `"true"`. Parsed workflows are traversed as
`serde_json::Value`; mapping keys iterate in sorted order, while sequence order
is preserved. Duplicate mapping keys are rejected by the parser.
`workflow_yaml` is limited to the workflow contract test crates and is not a
general application YAML helper.

The separate `.github/workflows/act-validation.yml` workflow runs only on
manual dispatch. It exercises the full workflow through Act in Docker to check
local Act compatibility, including step routing, action execution, shell
availability, and runner protocols. That result does not establish parity with
GitHub-hosted runners; the hosted `build-test` job remains the repository gate.
Contributors can also opt into this local integration run with
`make test WITH_ACT=1`. It first runs the outer Rust tests, then Act runs the
CI workflow with its ordinary test step and without hosted coverage collection.
The Makefile maps `ubuntu-latest` to `catthehacker/ubuntu:act-latest`, so Act
does not prompt for an image interactively. On Linux, the host needs Docker,
Act, `clang`, `lld`, `python3`, and `cargo-audit`, plus a GitHub token for
nested actions. The ordinary PR contracts and hosted lint retain the cold
Whitaker driver construction and real repository check, so the stubbed command
contracts do not replace compiler integration evidence.

Use `make act-contract-smoke` for the focused Act compatibility check. It runs
an ignored Rust test against a derived copy of the CI workflow, with explicit
fixture actions and controlled command executors; it checks step routing and
failure propagation without rerunning the full repository suite in Docker. Use
`make act-validation` or `make test WITH_ACT=1` for a full local Act run. To
exercise actual Dylint driver construction on both cache states, run
`make whitaker-driver-integration`; it creates a private driver directory and
runs `make lint-whitaker` cold, then warm. Hosted CI's lint step also uses a
fresh runner-temporary driver directory for each job, preserving cold driver
construction as part of the real repository gate.

A scheduled `.github/workflows/mutation-testing.yml` workflow also runs
`cargo-mutants` via the shared reusable workflow, daily at 09:15 UTC by default
and on manual dispatch from the Actions tab. It is informational and does not
gate pull requests. Dependabot keeps its pinned reusable-workflow SHA current.
Mutation testing introduces small source changes and checks that tests fail in
response. Promote surviving mutants into tests that cover the missed behaviour.

Scheduled runs mutate files changed within the detection window; manual runs
mutate the whole crate across shards. When adopting the workflow in another
repository, choose an unclaimed daily slot. The `mutation` job uses a
least-privilege token with `contents: read` and `id-token: write` for workflow
source resolution. The job summary reports per-target outcomes and surviving
mutants, while each shard uploads its `mutants.out/` directory as a
`mutation-report-*` artefact. Runs with no relevant changes finish with a skip
message. Surviving mutants and timeouts leave the run green; investigate failed
runs for usage errors, an already-failing test baseline, or internal errors.

`coverage-main.yml` measures coverage on pushes to `main` and on dispatch from
`main`, and is the only CodeScene caller; `ci.yml` measures pull requests for
their own ratchet, at the same `generate-coverage` revision with
`publish-artefact: 'false'`, and names no CodeScene token, host or command. The
publisher job runs in the `codescene` environment, which admits `main` alone
and holds `CS_ACCESS_TOKEN` as an environment secret. A
`Check CodeScene token availability` step (id `codescene_token`) runs exactly
`echo "available=${{ secrets.CS_ACCESS_TOKEN != '' }}" >> "$GITHUB_OUTPUT"`,
with no `if:` and no `env`. The upload runs only when that output is `true` and
`github.ref` is `refs/heads/main`, takes the token as its `access-token` input
so the workflow binds it in no `env` of its own, and uploads with
`mode: upload` and no checksum input. Publisher runs share the concurrency group
`coverage-main-${{ github.ref }}` with `cancel-in-progress: false`: a running
publisher is never cancelled, and a newer trigger replaces an older pending
run, so the newest trigger's run is the one that publishes. A merge made by the
Dependabot automerge workflow's `GITHUB_TOKEN` fires no push event, so it
publishes nothing until a dispatch from `main` or the next push.
`tests/codescene_publisher.rs` holds the shape over the committed workflows.

## Tooling

The estate standard is LLVM, which is the default backend here; review is due
14 May 2027 under the
[estate ADR](https://github.com/leynos/concordat/blob/main/docs/adrs/adr-0004-cranelift-is-not-part-of-the-rust-build-standard.md).
The `[profile.dev] codegen-backend = "cranelift"` selection in
`.cargo/config.toml` is commented out. Uncommenting it is a persistent opt-in
that also needs the tests that assert the LLVM default updated; Cranelift does
not unwind, so no test may rely on a caught panic under it. The
`[unstable] codegen-backend` key and the component stay. Every `rustflags`
source in `.cargo/config.toml` enables the parallel `rustc` frontend with
`-Zthreads=8`. On native x86_64 GNU Linux, Cargo selects
`scripts/native-clang-linker.sh` and `-fuse-ld=mold`. The wrapper gives Clang
`BUILD_TOOLS_PREFIX/bin` as its first linker search directory, so bare Cargo
builds use the pinned `ld.mold` rather than a system copy. The wrapper refuses
an absent, diverted, or wrong-version linker before a development link; it
shares this verification with Make preflight through
`scripts/build-tools-common.sh`. Cargo applies one `rustflags` source; an
assigned `RUSTFLAGS` replaces them all, so the Makefile restates both flags in
`DEV_RUST_FLAGS` for targets that assign `RUSTFLAGS`, appending them to any
inherited caller flags (including setup-rust's CI value). Use `make release`
for a production build and `make package` for a verified Cargo archive. Both
commands assign `RELEASE_RUST_FLAGS`, select LLVM for the dev and release
profiles, clear inherited encoded Rust flags, and select Clang directly on
native x86_64 GNU Linux. The package includes `.cargo/config.toml`; its
verification build therefore needs the same explicit production route. Direct
`cargo build --release` and `cargo package` still inherit Cargo's development
`rustflags` and are not production routes. Coverage assigns its own flags,
selects LLVM for the dev profile, and uses `lld` because LLVM coverage tooling
expects LLVM-compatible code generation and linker behaviour.
`tests/build_standard_contract.rs` checks the configuration sources and recipes.

Figure 1 shows how Cargo and Make select compiler and linker settings for the
main build routes. Bare Cargo and development Make builds use LLVM and the
parallel frontend; supported native x86_64 GNU Linux builds use the Clang
wrapper and pinned `mold`. Coverage uses LLVM and `lld`; release and package
builds use LLVM and the platform linker. This diagram excludes the separate
Whitaker clean-environment route described below.

```mermaid
flowchart TD
    Start[Build or test command] --> Route{Build route?}
    Route -->|Bare Cargo| Config[Cargo config defaults]
    Route -->|Development Make| Compose[Compose inherited flags with DEV_RUST_FLAGS]
    Route -->|Coverage| Coverage[Use COVERAGE_RUST_FLAGS and LLVM]
    Route -->|Release or package| Release[Use RELEASE_RUST_FLAGS and LLVM]
    Config --> Dev[LLVM and parallel rustc frontend with -Zthreads=8]
    Compose --> Dev
    Dev --> Linux{Supported native x86_64 GNU Linux?}
    Linux -->|Yes| Mold[Clang wrapper selects pinned mold]
    Linux -->|No| Platform[Use platform linker]
    Coverage --> Lld[Use lld]
    Release --> Platform
```

Whitaker keeps its two Cargo operations separate. Dylint builds its temporary
driver outside the repository and receives no application `RUSTFLAGS`, encoded
flags, backend override, target, or linker override. The repository check runs
from the repository root, where Cargo reads the defaults above; Dylint adds
`-D warnings` and the configured Polonius flags only to that check through
`DYLINT_RUSTFLAGS`. This preserves LLVM, `-Zthreads=8`, and the native
wrapper/mold route for lint while leaving the coverage route on LLVM and `lld`.
The clean driver boundary also removes target-specific Rust flags, which Cargo
would otherwise append after the configured mold linker argument. The native
build preflight also runs for direct `make lint-whitaker` calls, rejecting
`--target` and `--target=<triple>` while allowing `--target-dir`.

## Lint baseline

The single-crate lint tables live in the root `Cargo.toml`; new packages in a
future workspace must inherit the workspace lint tables. `clippy.toml` sets
cognitive complexity to 9, argument count to 4, function length to 70 lines,
and nesting depth to 4. Fix findings at their source. Keep exceptions narrow,
documented, and reasoned; do not use lint allowances to defer work. Code that
reads environment values should receive an injected `mockable::Env` or a narrow
equivalent, and tests should use `MockEnv` or a child process with controlled
`Command::env` settings. The pinned nightly in `rust-toolchain.toml` supplies
`clippy`, `rustfmt`, `rust-analyzer`, `rustc-codegen-cranelift-preview`,
`llvm-tools-preview`, and `rust-src` for the required lint, formatting,
analysis, development, and coverage routes. The library sources keep rustc's
`trybuild` diagnostics identical on a developer host and in CI, where a minimal
toolchain installation would otherwise omit the standard-library snippets.

Rust denies unknown, renamed, and removed lints, unsafe code, and missing
documentation. Rustdoc denies missing crate-level documentation, broken
intra-doc links, private intra-doc links, bare URLs, invalid HTML tags, invalid
code-block attributes, and unescaped backticks. Clippy denies assertions
without diagnostic messages and rejects direct process-environment readers,
iterators, and mutation functions. Its `missing_docs_in_private_items` lint is
denied, so private items also require Rustdoc documentation. Warnings fail
documentation, lint, test, and doctest gates.

Run `make install-build-tools` after checking out the project. On native x86_64
GNU Linux, it installs the pinned `mold` release and verifies its archive
against `tools/mold/SHA256SUMS`, and installs the repository's pinned nightly
with its required components, including rust-analyzer. On x86_64 GNU Linux,
`make check-build-tools` asks Clang which `ld.mold` it will execute, checks its
link plan and version against `tools/mold/VERSION`, and fails if Clang selects
a different executable. It also checks that the nightly and every pinned
component are installed. It checks clang for native Linux builds, and
`make coverage` also checks clang and lld. Development Make targets run this
check before Cargo. The Makefile exports `BUILD_TOOLS_PREFIX` (default
`~/.local`) for the native Clang wrapper and prepends its `bin` directory to
`PATH` for direct tools. The installer and checker belong to the root build
workflow. Callers may use them directly or through Make targets. CI, Act,
mutation testing, and the main coverage job install the tools before running
tests. The measured coverage command and release build still use their separate
linker flags. The supported `mold` configuration is native x86_64 GNU Linux;
x86_64 Linux musl and cross-target builds do not select this route. Make
preflight rejects cross targets and encoded Rust flags that could bypass the
selected linker or flags. It accepts an unset, LLVM or Cranelift development
backend; coverage explicitly selects LLVM after its coverage-specific
preflight. An explicit native target linker must remain the repository's Clang
wrapper so its search directory and the `mold` link argument apply together.

The `mold` 2.41.0 version and x86_64 archive digest in `tools/mold/` come from
the merged Netsuke build-standard follow-up
`4af7b348aa09de5a25fbd2d4f9c396999baedbc8`. The installer downloads the release
archive from `rui314/mold`, verifies the recorded digest, and fails if the
download, checksum, unpack, or toolchain installation fails.

Install `clang`, `lld`, `python3`, and `cargo-audit` before running the full
generated workflow locally on Linux. `make install-build-tools` supplies the
pinned `mold` and nightly toolchain.

## Spelling policy

Markdown uses en-GB-oxendict spelling enforced by the shared
`typos-config-builder` gate. Run `make spelling`.

`typos.toml` is generated output. The gate regenerates it on every run from the
live shared estate dictionary and the `typos.local.toml` overlay, so a word
added to the shared dictionary needs no change here. Because the dictionary is
live, `typos.toml` must never be drift checked in continuous integration. Add
narrow repository-specific identifier, API, proper-name, or fixture exceptions
to `typos.local.toml`; hand-editing `typos.toml` is not supported and any edits
are overwritten on the next run.

### Security audit ignores

Security audit jobs may set `CARGO_AUDIT_IGNORES` for narrowly scoped RustSec
advisories that affect unused or tooling-only dependency paths. Keep each
ignore tied to a documented runtime impact analysis, and remove it when the
affected dependency leaves the graph or the project starts using the advised
runtime path.

## Workflow pins and Dependabot

Dependabot owns the upgrade of GitHub Actions and reusable workflows, including
calls into `leynos/shared-actions`. The hosted action contract deliberately
records exact revisions, names, ordering, and required inputs. A revision bump
must update the workflow and its reviewed contract together; the failing test
keeps that change visible for review rather than accepting a pin change alone.

Reusable-workflow caller tests enforce a different boundary: they check the
referenced workflow path, that its ref is a full commit SHA, and the caller's
triggers, permissions, and required inputs. They do not bind the caller to one
specific reusable-workflow SHA, so routine Dependabot bumps do not require a
test constant to change.

The narrow `RUSTFLAGS_PASSTHROUGH_REVISION` exception applies only while no
independent capability probe can establish that the shared `setup-rust` action
accepts the required `rustflags` input. In that case, assert the first revision
that provides the capability and document this boundary beside the test. Remove
the literal revision assertion once an independent capability probe is
available.

Reusable-workflow caller contract tests verify the *shape* of the caller. They
must not verify its specific SHA value.

- Do assert the workflow references the correct reusable workflow path.
- Do assert the ref is pinned to a full 40-character commit SHA, not a
  mutable branch such as `main` or `rolling`.
- Do assert the expected `on:` triggers, least-privilege `permissions:`, and
  the inputs the caller relies on.
- Do not hard-code the current SHA value as an expected string. Match it with
  a pattern instead.
- Do not fail a test purely because Dependabot bumped the pinned SHA.

```python
import re

SHA_RE = re.compile(r"^[0-9a-f]{40}$")

def test_uses_pinned_full_sha(caller_step):
    ref = caller_step["uses"].split("@")[-1]
    assert SHA_RE.match(ref), f"expected a 40-hex commit SHA, got {ref!r}"
```

For reusable-workflow callers, if behaviour genuinely depends on a feature only
present from a particular commit onwards, express that as a comment or a
changelog note, not as a test assertion on the caller's SHA string. The sole
exception is the `RUSTFLAGS_PASSTHROUGH_REVISION` boundary above: until an
independent probe can confirm that `setup-rust` supports `rustflags`, document
and assert the first capable revision. Remove that literal revision assertion
once the probe exists.

## Markdown formatting

Markdown follows the estate's `markdown-formatting-baseline` rule.

- `make fmt` rewrites Markdown with
  `mdtablefix --in-place --git --include-untracked --wrap --renumber --breaks
  --ellipsis --fences`,
  then runs `markdownlint-cli2 --fix "**/*.md"`.
- `make check-fmt` runs the same mdtablefix command with `--check` in place of
  `--in-place`, and fails when any file would change.
- `--git --include-untracked` selects the Markdown files Git tracks plus the
  untracked files Git does not ignore, so a new document is checked before it
  is staged.
- `.markdownlint-cli2.jsonc` carries the canonical markdownlint configuration.
  Keep its `config` entries and `ignores` globs; add repository-specific rules
  or globs beside them.
- CI installs mdtablefix 0.6.0 with the shared `install-mdtablefix` action
  before `make check-fmt`, and lints Markdown with
  `DavidAnson/markdownlint-cli2-action` over `**/*.md`.
- `tests/markdown_wiring.rs` holds that wiring by contract: `check-fmt` must
  run `mdtablefix --check --git --include-untracked` with its exit status
  reaching Make, the CI job must install mdtablefix before `make check-fmt`,
  and every lint action step must lint `**/*.md`. Each clause is also tested
  against weakened and equivalent fixtures.

Install mdtablefix 0.6.0 or later locally with
`cargo binstall --no-confirm mdtablefix@0.6.0`, or
`cargo install --locked mdtablefix@0.6.0`. Install markdownlint-cli2 with
`bun add --global markdownlint-cli2` or
`npm install --global markdownlint-cli2`.

## Implement against the recorded contracts

The
[roadmap 1.1 ExecPlan](execplans/1-1-resolve-decisions-to-mitigate-api-rework.md)
records the accepted Mornington pilot and the specification-to-runtime
handoff. The framework is unimplemented. Contract identifiers in the
[technical design](peregrine-design.md) are stable trace anchors: L rows cover
ordinary exits, C rows cover interruption/transfer, E rows select failures, H
rows constrain content/framing, and CFG01–CFG33 in §9.2 name configuration
rows. Cite a row alongside its section and V/I verification obligation.

CFG01–CFG33 are approved for the proving ground only. Capture configuration and
workload revisions with measurements and per-row retain/revise decisions after
the exercise, before accepting 1.0 values; see design §9.2 and ToR Q4.
Mornington's hexagonal architecture enables a controlled comparison through its
existing driving ports: keep domain logic and driven-port fixtures fixed,
compare direct calls with in-process Peregrine and socket execution, and assert
domain/effect outcomes separately from HTTP and transfer outcomes. Retain
framework-free domain tests as an independent oracle. The pinned Actix design
is not an executable baseline; only compare implementations once available. ToR
§9.2 assigns the downstream validation tasks; this slice adds no adapter.

Each later regression/behavioural test should name its contract row and V/I
obligation. Use finite cases for protocol partitions, properties for stop/order
and byte-budget invariants, snapshots for stable public representations, paired
compile-pass/fail cases for ownership, and native-socket checks for parser and
transfer boundaries. Observe peak accumulator size before append; an error-only
assertion cannot detect append-then-discard. Include zero-hook witnesses and
negative controls that violate dispatch-once, stop, unwind, secrecy, or permit
release expectations. Do not replace semantic tests with searches for prose.

The pure-kernel Verus proof belongs to roadmap 1.2.2. Its production refinement
and generated async traces remain necessary; no documentation gate proves the
future engine. Keep compiler/tool identities, actual proof commands, premises,
bounds, and deliberately failing mutations with the evidence. V1–V8 and their
owning tasks are recorded in design §11.1 and the ExecPlan.

Inject environment, clock, shutdown signals, identity, generators, and
application ports. Source values at the composition root; do not mutate process
environment in test fixtures. The application creates the runtime, subscriber,
recorder, and outbound adapters. Transport/body supervisors retain tracked
permits; in-process callers must drive their owned bodies or explicitly
supplied supervision. An unpolled future cannot promise timely timeout
observation.

For Git-backed gates in Lody, use the clean command environment required by the
supplied agent instructions. The validated pilot gates used
`NEXTEST_TEST_THREADS=2` to reduce process pressure without skipping tests.
Keep formatting, lint, and tests sequential; do not bypass shared compiler
admission or remove inherited compiler wrappers. Distinguish local green gates,
CLI review, hosted assessment, and runtime conformance evidence.

## Fetching dependencies before tests

Some tests start their own `cargo`. Cargo resolves dependencies while it holds
the package-cache lock in `$CARGO_HOME`, so a nested `cargo` that resolves cold
can wait on another build for many minutes, or reach the network in the middle
of a test. `make test` therefore runs `cargo fetch --locked` first, for the
effective test target (`CARGO_BUILD_TARGET` when set, otherwise the host), and
a failed fetch stops the run before any test starts. Nested cargo calls in
tests then run offline: the contract tests pass `--offline` or set
`CARGO_NET_OFFLINE`, and `trybuild` always passes `--offline` to the cargo it
starts. Prepare a direct `cargo test` or `cargo nextest` run with the same
fetch first. The estate lint rule `nested-cargo-offline-tests` checks both
halves. No Cargo configuration file here sets `build.target`; if one ever does,
the fetch must name that target too.

## Nested builds before the tests

Four test binaries start nested builds inside their own timed bodies:
`ownership_contract` and `service_injection_contract` compile every UI fixture
through `trybuild`, and `resource_policy_example_executable` and
`service_injection_example_executable` build the published examples.
`make prepare-nested-builds` pays for all four, with no wall-clock cap, through
`prepare-ownership-contract`, `prepare-service-injection-contract`,
`prepare-resource-policy-example`, and `prepare-service-injection-example`. A
nextest kill timer on that wait cancelled whole runs with no test executed when
a shared compile pool was saturated, so the CI job ceiling and the 60-minute
`global-timeout` bound the warm-up instead, and a failing warm-up fails with
its own error. `make test` depends on the target and sets
`NESTED_BUILDS_PREPARED`. A direct or coverage `cargo nextest run` runs the
matching setup script in `.config/nextest.toml`, which delegates to the same
target with `NESTED_WARMUP_INHERIT=1` (so the warm-up builds under exactly the
caller's environment) and carries no `terminate-after`. Such a run still pays
for the delegated warm-up inside `global-timeout`; that is the remaining limit,
and `make test` is not exposed to it.

## Dependency baseline

[ADR 008](adrs/adr-0008-dependency-and-licence-baseline.md) records the
dependency-admission policy, and
[the dependency baseline](dependency-baseline.md) is its living register: the
supported baseline, the dated licence review, the caret-floor evidence, and the
feature posture. This section is the operating manual for that policy.

Three gates enforce it:

- `make test` runs `tests/dependency_baseline.rs`, which reads `Cargo.toml` and
  fails, naming the table, crate, and rule, on a non-caret requirement, an
  unreviewed declaration form or manifest table, a declaration without a
  matching record, a record whose `used-by` path does not exist, a
  `feature-rationale` that does not match the declaration (an explicit empty
  `features = []` needs one), or a `[features]` table or `optional` dependency.
  The crate declares no features; design §11's feature-matrix work comes first
  if one is ever needed.
- `make deny` fetches every platform's packages, checks the local `cargo-deny`
  version against `tools/cargo-deny/VERSION`, and runs
  `cargo deny --offline --locked check licenses bans sources` against
  `deny.toml`. Install the pinned tool under the configured
  `BUILD_TOOLS_PREFIX` (default `~/.local`) with `cargo binstall`, or with the
  pinned `cargo install` alternative shown in the
  [users' guide](users-guide.md); the Makefile puts `$(BUILD_TOOLS_PREFIX)/bin`
  ahead of the rest of `PATH`.
- `make check-dependency-floors` runs `scripts/check-dependency-floors.sh`. It
  copies the tracked and untracked-but-not-ignored files present in the
  worktree (excluding `.cargo/`; a tracked path deleted without staging is
  skipped), refuses to run when Cargo's effective `net.offline` is enabled as
  queried from the scratch tree, and resolves with
  `cargo generate-lockfile -Zdirect-minimal-versions` against the live
  crates.io index. Querying from the scratch tree means a nearer configuration
  under `target/` that enables offline mode is refused, not just one at the
  repository root. It fails if any direct dependency resolves above its floor,
  prints one `dependency-floors: <table> <crate> <version>` line for each
  verified floor, and type-checks with `--all-targets --all-features --locked`.
  The scratch tree and build directory can be deleted when no longer needed.
  `tests/dependency_floors.rs` and its `cases`, `kinds`, `offline`, and
  `worktree` child modules drive the script against a stub Cargo and fixture
  metadata (`tests/support/dependency_floors.rs`) to cover the floor comparison
  and its report, the `dev-dependencies` table mapping, the offline guard from
  the scratch tree including a deeper configuration and `CARGO_NET_OFFLINE`
  precedence, worktree copying (including a broken symlink), non-caret and
  pre-release rejection, and optional or missing dependencies without a network
  fetch or a real build.

### Admit one dependency

A later task can admit one development dependency on its own. The admission of
`insta` 1.49.0 is the worked example:

1. Check that crates.io publishes a version whose licence and features fit the
   allow-list, then declare it with a full caret requirement and the smallest
   feature set that compiles:

   ```toml
   insta = { version = "1.49.0", default-features = false }
   ```

2. Write its record in `Cargo.toml` beside the other records, with every path
   in `used-by` existing in the tree:

   ```toml
   [package.metadata.dependency-baseline.dev-dependencies.insta]
   purpose = "snapshots of the dependency-baseline report and the E1 service-injection outcome table"
   used-by = ["tests/dependency_baseline.rs", "tests/service_injection.rs"]
   feature-rationale = "default colour-output feature unused; plain-text snapshots only"
   ```

3. Update the lockfile with `cargo update --workspace` (or the `cargo` command
   that added the package) and review `git diff Cargo.lock`.
4. Run `make deny` without widening the allow-list. When the new package's
   licence is already allowed, it passes; add its line to the dated licence
   review in [the dependency baseline](dependency-baseline.md).
5. Run `make check-dependency-floors` without raising another floor. If the
   new crate's floor is honest it passes at the declared version.
6. Run `make check-fmt`, `make lint`, and `make test`.

### Admit a runtime dependency or a dependency feature

A new runtime dependency uses the same six steps, declared in `[dependencies]`
with its record under `[package.metadata.dependency-baseline.dependencies]` and
`used-by` naming the `src/` path that uses it. When the crate selects a
dependency family that design §12 leaves unselected (routing, serialization,
instrumentation, or transport), record that design decision in an Architectural
Decision Record (ADR) before the mechanical steps; the gates then enforce the
same caret, licence, floor, and register rules. A runtime floor found dishonest
is escalated under ADR 008 rather than raised automatically.

A feature on an existing dependency is added only when the gate or library code
needs it. Declare the feature (or `default-features = false`) and write or
update the record's `feature-rationale`; the contract requires a non-empty
rationale whenever the declaration carries a `features` key, even
`features = []`, or disables defaults. Then run `make deny` and
`make check-dependency-floors`, because an enabled dependency feature can pull
new packages into the lockfile. A new Cargo feature on this crate itself, an
`optional = true` dependency, or a `[features]` table is not this route: design
§11 requires the feature-matrix work first, with an ADR naming the supported
build combinations.

A non-registry source follows the exception in the next section.

### Non-registry source exception

All direct dependencies come from crates.io. `deny.toml` denies unknown
registries and Git sources, and the manifest contract accepts only the keys
`version`, `features`, and `default-features` (it rejects `optional` under the
feature rule and any other key under the form rule). Admitting a crate from
another registry or a Git source is therefore a reviewed policy change: a
contributor amends ADR 008 to name the source and explain why crates.io is
unsuitable, updates the contract's reviewed-key list and `deny.toml`'s
`[sources]` table in the same change, and records the crate like any other.
Roadmap task 1.2.2 uses this route if `vstd` is not on crates.io.

### Triage a licence failure

When `make deny` fails on a Dependabot pull request because a new transitive
package carries a licence outside the allow-list:

1. Read the failing package and expression from the `make deny` output. If the
   package offers an allowed branch (for example `MIT OR Apache-2.0`), the
   failure is not a licence problem; check the expression spelling.
2. If the licence is permissive and ISC-compatible and the package is
   appropriate for the graph, open a review change on `main` that adds the
   identifier to `[licenses].allow` in `deny.toml`. Do not edit the Dependabot
   branch.
3. Comment `@dependabot rebase` on the pull request so it picks up the new
   allow-list, then confirm `make deny` passes there.
4. If the licence is copyleft or unknown, or the package is not appropriate,
   do not widen the list. Pin or replace the dependency, or close the update
   with the reason recorded.

A routine grouped update should never need a new identifier for a package that
already offers an allowed branch; the allow-list is pre-approved for exactly
that reason.

### Triage a floors failure

`make check-dependency-floors` resolves against the live crates.io index, so a
new upstream release or a yanked floor can fail it without a repository change.
The maintainer (`leynos`) triages it:

1. Read the `dependency-floors:` diagnostic. It names the direct dependency
   whose resolution is above its floor, or Cargo's conflict names the forcing
   package.
2. If the failure is a new transitive release requiring a newer direct
   version, or the old floor was yanked, decide whether the floor should move.
   A development floor is raised to the lowest passing version in a reviewed
   change, with the reason recorded in the crate's `purpose` only if relevant,
   in the baseline record, and in the change description. A runtime floor that
   fails is escalated under the policy in ADR 008.
3. If the floor is still honest and an external release changed transitive
   resolution, note the forcing package on the pull request and rerun.
4. Confirm the result with `make check-dependency-floors` and record any raise
   in [the dependency baseline](dependency-baseline.md).

The floors job in `.github/workflows/dependency-floors.yml` is not a required
check; it runs on pull requests touching code or the manifest, weekly, and on
dispatch.

A scheduled run of `dependency-floors.yml` that fails or is cancelled opens an
issue, or comments on the one already open, through the
`report-scheduled-failure` action from `leynos/shared-actions`.

### Bump `cargo-deny`

The `cargo-deny` version is pinned once in `tools/cargo-deny/VERSION`. Bump it
in its own reviewed change: edit the pin, update the licence listing in
[the dependency baseline](dependency-baseline.md) if the tool's classification
changed, install the new version locally, and run `make deny`. `make deny`
fails with `build-tools: cargo-deny <version> is required` when the local copy
is another version; CI installs the pinned version from the same file. Do not
combine a tool bump with a dependency update.

### Support modules' reuse policy

The dependency baseline report takes an explicit `ManifestRoot` result. Only
the real manifest test opens the checkout. Inline manifests, snapshots and
scenarios supply their own path inventories. A failed open retains the root and
I/O message in the diagnostic for each affected record.

`tests/dependency_baseline.rs` loads its support files as child modules through
`#[path]`: `requirement.rs` (classification), `manifest.rs` (extraction and
declaration-form checks), `records.rs` (record comparison), `records_paths.rs`
(manifest-root path checks), `property.rs` (the generated property),
`report.rs` (sorted diagnostics), `snapshot.rs`, and the BDD bindings in
`bdd.rs`. These modules belong to that test binary; they are not shared support
and must not be imported by other test binaries or production code. A later
contract that needs manifest parsing moves the relevant modules to
`tests/support/` through a documented change that updates this section, rather
than copying them or adding a second manifest parser.

`tests/support/tested_examples.rs` is shared support for the
`<!-- tested-example: <identifier> -->` markers that the
[documentation style guide](documentation-style-guide.md) requires before every
fenced example in a user-facing document. It loads the shipped document text,
recognizes backtick and tilde fences, requires a closing fence to use the
opening delimiter at least as wide as the opener, and rejects fences prefixed
by list markers. A quoted example must keep its marker, opener, body and closer
at the same quote depth. Four spaces of indentation inside the container make a
delimiter part of the body. The loader also rejects an unmarked fence, an
unterminated fence, a missing identifier, a duplicate identifier, and a marker
not followed immediately by a fence. `tests/users_guide_examples.rs` includes
it through `#[path]`, loads `docs/users-guide.md`, and runs each marked example
against recording stub `make` and `cargo` executables. Any later integration
test or BDD scenario that exercises a marked document example includes this
loader instead of copying a fence.

## The experimental spike module

`src/spike/` is the compile-time specimen roadmap task 1.1.3 left behind. It is
not a framework API and carries no stability promise. The
[technical design](peregrine-design.md) records the contracts it informs,
[ADR 007](adrs/adr-0007-resource-policy-and-body-erasure-boundary.md) records
the provisional shapes and their rejected alternatives, the
[evidence ledger](resource-policy-ownership-spike.md) states what the witnesses
establish, and the
[spike ExecPlan](execplans/1-1-3-compile-resource-policy-and-async-ownership-spike.md)
records the accepted scope.

The boundary has four parts:

- `Resource` is the application-owned value. It is `Send + Sync` and returns its
  own `Policy` plus a `ResourceObservation` built from allocations it owns.
- `Policy` is an owned value, not a borrow. `PolicyEnforcer` decides one
  admission and reports a `Decision`; the specimen ships no provider.
- `ResourceRunner::register` captures `resource.policy(method)` once for the
  method being registered and stores the result with the resource. Later
  admissions read the captured policy; they do not ask the resource again.
- `ErasedBody` is `Send` but deliberately not `Sync`. The responder future may
  move the body between threads, but two callers must not observe it at once. A
  change that makes the body `Sync` weakens the bound the ownership witnesses
  claim.

The specimen is not wired into `peregrine_web::greet`, a router, or a server.
It exists to record compiler acceptance and runtime ordering evidence.

Compiling it and its witnesses uses the direct dependencies recorded in the
register under [Dependency baseline](#dependency-baseline) and in
[the dependency baseline](dependency-baseline.md); the
[spike ledger](resource-policy-ownership-spike.md#dependency-review) keeps the
historical review as it stood when the evidence was first taken. The build
assumptions are the repository's pinned nightly, the default LLVM development
backend, and shared compile admission; do not pin a second toolchain for the
spike.

Focused validation:

```sh
cargo test --test ownership_contract
cargo test --test resource_policy_spike
cargo test --test resource_policy_identity
cargo test --test resource_policy_registration
cargo test --test resource_policy_cancellation
cargo test --test resource_policy_spike_bdd
cargo test --test body_adapter_spike
cargo test --test body_adapter_property
cargo test --test network_body_spike
cargo test --test spike_fixture_bounds
cargo test --test resource_policy_example
cargo test --test resource_policy_example_executable
cargo run --example resource_policy_spike
```

Those commands shorten the loop; they do not replace the commit gates.

## Maintain the spike fixtures

Roadmap task 1.1.3 left an experimental specimen under `src/spike/` and its
evidence under `tests/`. Neither is a framework API. Treat a change to them as
an experiment change: update the
[evidence ledger](resource-policy-ownership-spike.md) in the same commit and
rerun the focused targets it names.

- `tests/ui/ownership/` holds `trybuild` fixtures. A reviewed `.stderr`
  baseline records the pinned compiler's diagnostic; accept an update only
  after confirming the finding is a real contract change. Never run
  `TRYBUILD=overwrite` as a shortcut for a passing gate.
- `tests/support/spike/` holds fixtures shared by several integration binaries.
  `#[path]` inclusion means each binary compiles its own copy of a module, so
  an item that only a sibling uses looks unused in that copy. A module shared
  by more than one binary may therefore carry a module-scoped `dead_code`
  allowance with a reason; a module with a single consumer must not carry one
  (`network.rs` is the worked example). Do not widen an allowance to an
  unrelated module, and do not add one to a new module that a single binary
  needs. Keep new shared fixtures there rather than copying them per test, and
  prefer adding a member to a module that is already shared over creating a
  second module that would need its own allowance.
- The enforcer fixture suspends on a `tokio::sync::Notify` rendezvous. Do not
  drive that rendezvous for a request admission denies before the hook; the
  wait would never be satisfied.
- `tests/network_body_spike.rs` binds an ephemeral loopback port and joins or
  aborts its server task. Deadlines there are failure bounds, not timing
  assertions; do not convert them into sleeps. Its witnesses compare the
  request bytes the responder recorded, so a same-length substitution fails.
- `tests/spike_fixture_bounds.rs` pins the fixture's trailer bound.
  `DrainedBody::record_trailers` checks the cumulative `HeaderMap::len`, which
  counts every stored value, before calling `normalize_trailers`, because a
  normalization done first would copy an over-long set before the bound could
  reject it. `HeaderMap::iter` visits every value, so repeated names are not a
  reason for the pre-check; ordering is.
- `tests/support/spike/cases.rs` builds the frame cases that both
  `body_adapter_spike` and `body_adapter_property` use. Change a case there
  rather than in one binary, or the named witnesses and the generated property
  will describe different frame classes.
- `tests/resource_policy_example.rs` loads `examples/resource_policy_spike.rs`
  as a module so `cargo test` exercises the example's own assertions. Keep the
  example's `demonstrate` function public and free of printing.
- The synthetic body is `Send` but not `Sync` by design. A change that makes
  it `Sync` silently weakens the bound the body witnesses claim.

Record compiler identity with the evidence. The specimen's ledger states the
pinned nightly, the observed borrow-checker posture, and the canary command
that produced it. Re-record the posture when the nightly moves rather than
inferring it from the channel name, and keep compiler acceptance separate from
application-level claims.

## The service-injection specimen

`examples/service_injection/` is the roadmap 1.3.1 experiment. Its application
layer owns its ports and imports no framework, HTTP, or adapter type; the
composition module is the only one that sees every layer. Tests mount the
modules through `tests/support/service_injection/specimen.rs`, which declares
the same four modules at its own root so the example's relative `super::`
imports resolve in both compilation modes. The
[experiment ledger](service-injection-experiment.md) records the measurements
and [ADR 009](adrs/adr-0009-resource-service-storage.md) the retained boundary.

Port erasure convention. Each application owns its boxed future alias
(`PortFuture`) and its bridges beside its ports. Peregrine exports no alias or
bridge, because axiom A1 forbids ports from depending on the framework. The
forward bridge is `impl<T: NativePort> ErasedPort for T` and must keep its
implicit `Sized` bound; the reverse bridge is
`impl NativePort for dyn ErasedPort`, which relies on the compiler's built-in
object implementation. Adapters may call either port but must not define
bridges. `Send` belongs in the native port return type, in `PortFuture`, in
both bridges' boxed futures, and in the `async-trait` responder future.

Fixtures. `tests/ui/service_injection/` holds the reviewed compile fixtures. A
`.stderr` baseline records the pinned compiler's diagnostic; accept an update
only after confirming a real contract change. A diagnostic-only wording change
from a pinned toolchain update is a permitted contract-preserving update: the
reviewer inspects the new diagnostic and confirms that the intended compile
failure remains, and only then accepts the regenerated baseline. Never use
`TRYBUILD=overwrite` as a shortcut for a passing gate. The contract binary is
in the `nested-cargo-builds` group and warms before timed tests (NC-010).
Because some diagnostics quote the standard library, the pinned toolchain
includes the `rust-src` component; without it a minimal CI installation would
render the same error without those snippets and fail the reviewed baseline.

Dependencies. `insta` 1.49.0 is a development-only dependency with default
features off. It supplies the snapshot assertion in
`tests/service_injection.rs` and stores the reviewed table in
`tests/snapshots/service_injection__service_injection_outcomes.snap`; the
lockfile gains only `insta` and its `similar` dependency. A changed snapshot is
accepted only after the rendered table's semantic checks confirm the change is
intended.

Measurement commits. Measurement commits carry an
`E1-Measurement: <scenario>/<shared|G|H|E>` trailer. Count files and sites with
`git show --numstat --format= <commit> -- examples/service_injection` and by
reading the same diff; do not rewrite a measurement commit, add a corrected
tagged commit instead. A shared port that no arm consumes yet may carry an
item-scoped `#[expect(dead_code, reason = ...)]` on the port until its first
consumer removes it.

Focused validation:

```sh
cargo test --test service_injection_contract
cargo test --test service_injection
cargo test --test service_injection_identity
cargo test --test service_injection_failures
cargo test --test service_injection_bdd
cargo test --test service_injection_equivalence
cargo test --test service_injection_layering
cargo test --test service_injection_example_executable
cargo run --example service_injection
```

## Toolchain updates

`rust-toolchain.toml` pins a dated nightly. Dependabot's `rust-toolchain` entry
in `.github/dependabot.yml` (directory `/`, weekly on Thursday at 09:00 in
`Etc/UTC`, the `dependencies` and `rust-toolchain` labels, one
`minor-and-patch` catch-all group) opens a pull request when a newer toolchain
exists. Review it like any other change: CI builds and tests the project on the
new toolchain. Dated nightly versions carry no SemVer meaning, so whether
Dependabot groups a bump or opens it alone depends on how it classifies the
version; both are normal. The entry sets no cooldown: a cooldown would filter
out the same-day Thursday nightly, and the weekly schedule already does that
job.

## YAML lint

`make lint` runs `make yamllint` and `make actionlint` as prerequisites.
`make yamllint` runs `yamllint --strict` over every tracked `.yml` and `.yaml`
file, reading `.yamllint.yml`, which extends the estate base
`.yamllint-estate.yml` (a verbatim copy of the concordat canon; do not edit
it). The base ignores Helm chart templates (`**/charts/**/templates/`), so a
tracked file there is passed to yamllint but not checked, and a local `ignore`
in `.yamllint.yml` replaces that entry rather than adding to it. Run it from
the repository root, because yamllint resolves `extends` against the current
directory. `make actionlint` checks the GitHub Actions workflows, accepting the
runner labels in `.github/actionlint.yaml`, and runs ShellCheck over their Bash
and `sh` `run:` scripts when it is on `PATH` (it skips PowerShell steps).

Install the tools locally at the versions CI uses:
`uv tool install yamllint==1.38.0`, and the `actionlint` 1.7.12 and
`shellcheck` 0.11.0 release binaries (a package manager's builds can differ and
change what the lint reports). CI installs the same pinned versions with the
`install-yaml-lint` action of `leynos/shared-actions` before it runs
`make lint`. The `YAMLLINT` and `ACTIONLINT` variables name the commands when
they are not on `PATH`.

# Repository layout

This document describes the generated Peregrine Web repository layout. It is
the canonical reference for where source code, tests, configuration,
automation, and long-lived documentation belong.

## Top-level tree

The tree below shows the generated repository structure. It is intentionally
compact and omits build output such as `target/`.

```plaintext
.
├── .cargo/
│   └── config.toml
├── .github/
│   ├── dependabot.yml
│   └── workflows/
│       ├── act-validation.yml
│       ├── ci.yml
│       ├── dependency-floors.yml
│       └── mutation-testing.yml

├── docs/
│   ├── contents.md
│   ├── dependency-baseline.md
│   ├── developers-guide.md
│   ├── repository-layout.md
│   ├── users-guide.md
│   └── ...
├── examples/
│   ├── resource_policy_spike.rs
│   └── service_injection/
│       ├── application/
│       ├── composition/
│       │   └── validation.rs
│       ├── http_adapter/
│       ├── outbound/
│       ├── composition.rs
│       └── main.rs
├── src/
│   ├── spike/
│   │   ├── body.rs
│   │   ├── invoke.rs
│   │   ├── method.rs
│   │   ├── mod.rs
│   │   ├── policy.rs
│   │   ├── policy_enforcer.rs
│   │   ├── request.rs
│   │   └── resource.rs
│   └── lib.rs

├── scripts/
│   ├── build-tools-common.sh
│   ├── check-build-tools.sh
│   ├── check-dependency-floors.sh
│   ├── install-build-tools.sh
│   └── native-clang-linker.sh
├── tests/
│   ├── dependency_baseline/
│   │   ├── snapshots/
│   │   │   └── dependency_baseline__snapshot__combined_diagnostics.snap
│   │   ├── bdd.rs
│   │   ├── manifest.rs
│   │   ├── manifest_cases.rs
│   │   ├── property.rs
│   │   ├── records.rs
│   │   ├── records_cases.rs
│   │   ├── records_paths.rs
│   │   ├── report.rs
│   │   ├── requirement.rs
│   │   └── snapshot.rs
│   ├── features/
│   │   ├── dependency_baseline.feature
│   │   ├── resource_policy_spike.feature
│   │   └── service_injection.feature
│   ├── snapshots/
│   │   └── service_injection__service_injection_outcomes.snap
│   ├── support/
│   │   ├── dependency_floors.rs
│   │   ├── service_injection/
│   │   │   ├── cases.rs
│   │   │   ├── fixtures.rs
│   │   │   ├── generators.rs
│   │   │   └── specimen.rs
│   │   └── spike/
│   │       ├── admission.rs
│   │       ├── cases.rs
│   │       ├── components.rs
│   │       ├── fixtures.rs
│   │       ├── frames.rs
│   │       ├── network.rs
│   │       └── synthetic.rs
│   ├── ui/
│   │   ├── ownership/
│   │   └── service_injection/
│   ├── body_adapter_property.rs
│   ├── body_adapter_spike.rs
│   ├── dependency_baseline.rs
│   ├── dependency_floors/
│   │   ├── cases.rs
│   │   ├── kinds.rs
│   │   ├── offline.rs
│   │   └── worktree.rs
│   ├── dependency_floors.rs
│   ├── network_body_spike.rs
│   ├── ownership_contract.rs
│   ├── resource_policy_cancellation.rs
│   ├── resource_policy_example.rs
│   ├── resource_policy_identity.rs
│   ├── resource_policy_spike.rs
│   ├── resource_policy_spike_bdd.rs
│   ├── service_injection.rs
│   ├── service_injection_bdd.rs
│   ├── service_injection_contract.rs
│   ├── service_injection_equivalence.rs
│   ├── service_injection_example_executable.rs
│   ├── service_injection_failures.rs
│   ├── service_injection_identity.rs
│   ├── service_injection_layering.rs
│   ├── spike_fixture_bounds.rs
│   └── stub.rs
├── tools/
│   ├── cargo-deny/
│   │   └── VERSION
│   └── mold/
│       ├── SHA256SUMS
│       └── VERSION
├── AGENTS.md
├── Cargo.toml
├── LICENSE
├── Makefile
├── README.md
├── clippy.toml
├── codecov.yml
├── deny.toml
└── rust-toolchain.toml
```

## Path responsibilities

- `.cargo/config.toml`: Configures Cargo defaults for local development,
  including Linux linker and code-generation settings.
- `.github/dependabot.yml`: Configures automated dependency update checks.
- `.github/workflows/act-validation.yml`: Runs the full workflow through Act
  on manual dispatch to check local runner compatibility. Pull requests use
  workflow and command contract tests in the hosted `build-test` gate.
- `.github/workflows/ci.yml`: Runs the generated project's continuous
  integration checks.
- `.github/workflows/dependency-floors.yml`: Runs `make check-dependency-floors`
  on pull requests touching code or the manifest, weekly, and on dispatch. It
  is not a required check.
- `.github/workflows/mutation-testing.yml`: Runs scheduled mutation testing
  through the shared `mutation-cargo` reusable workflow.

- `docs/`: Holds long-lived reference documentation, guides, style rules, and
  design material.
- `docs/execplans/`: Holds living execution plans, including approval status,
  implementation milestones, and acceptance evidence. Completed plans retain
  the historical state at implementation time.
- `docs/contents.md`: Indexes the documentation set and should be updated when
  documentation files are added, renamed, or removed.
- `docs/terms-of-reference.md`: Records the product problem, intended users,
  scope, evidence, and open questions.
- `docs/dependency-baseline.md`: Records the supported baseline, the dated
  licence review, the caret-floor evidence, and the feature posture of the
  direct and resolved dependency graph.
- `docs/peregrine-design.md`: Describes the proposed framework architecture
  and contracts, distinguished from the generated implementation.
- `docs/polonius-ownership-experiment.md`: Contains paired API examples,
  compiler evidence, ownership constraints, and experiment acceptance criteria.
- `docs/resource-policy-ownership-spike.md`: Records the roadmap 1.1.3
  compiler posture, witness ledger, reproduction commands, and evidence limits.
- `docs/service-injection-experiment.md`: Records the roadmap 1.3.1
  pre-registered rules, compile evidence, measured change surface, and
  comparator verdicts.
- `docs/roadmap.md`: Sequences potential delivery using Goals, Ideas, Steps,
  and Tasks without date commitments.
- `docs/adrs/`: Holds architectural decision records. Proposed records remain
  non-binding until accepted.
- `docs/users-guide.md`: Explains how to use the generated project and its
  public build and test commands.
- `docs/developers-guide.md`: Explains the contributor workflow and local
  tooling used to work on the generated project.

- `docs/repository-layout.md`: Documents the repository tree and path
  responsibilities.

- `src/lib.rs`: Contains the library crate root and exported public API
  surface.
- `src/spike/`: Holds the roadmap 1.1.3 experimental specimen exported as
  `peregrine_web::spike`. It contains compile-time and runtime evidence, not a
  framework API; see the [evidence ledger](resource-policy-ownership-spike.md).
- `examples/resource_policy_spike.rs`: Runnable demonstration of the specimen.
  It checks its outcomes programmatically and exits non-zero on a missing
  observation.
- `examples/service_injection/`: The roadmap 1.3.1 specimen. Its `application`
  module owns the ports, `http_adapter` holds the three resource shapes,
  `outbound` holds the memory adapters, and `composition` is the only module
  that sees every layer. It is an experiment, not a framework API; see the
  [experiment ledger](service-injection-experiment.md).
- `scripts/build-tools-*.sh`, `scripts/check-build-tools.sh`, and
  `scripts/install-build-tools.sh`: Resolve the pinned build tools and provide
  the install and prerequisite checks used by the Makefile.
- `scripts/native-clang-linker.sh`: Gives Clang the pinned `mold` directory
  before its system linker search path for native x86_64 GNU Linux Cargo builds.
- `scripts/check-dependency-floors.sh`: Copies the worktree to a scratch tree
  under `target/dependency-floors/`, resolves direct dependencies at their
  caret floors with `-Zdirect-minimal-versions`, and type-checks every target
  there. `make check-dependency-floors` runs it.

- `tests/`: Holds integration and behavioural tests that exercise public
  behaviour.
- `tests/support/spike/`: Shared fixtures for the spike's integration binaries.
  Each binary includes only the modules it names, so the modules carry a
  narrowly scoped `dead_code` allowance and must not be copied per suite.
- `tests/ui/ownership/`: `trybuild` compile-pass and compile-fail fixtures,
  each bound to one named ownership or trait requirement.
- `tests/ui/service_injection/`: `trybuild` fixtures for the service-injection
  contract, including the missing-dependency and non-`Send` baselines.
- `tests/support/service_injection/`: Shared specimen wrapper, counting
  fixtures, case generators, and the independent oracle for the
  service-injection checks.
- `tests/features/`: Gherkin feature files bound to `rstest-bdd` scenarios.
- `tests/dependency_baseline/`: Child modules of `tests/dependency_baseline.rs`
  that hold the requirement classifier, manifest extraction, record comparison,
  manifest-root path checks, property, sorted report, snapshot, and BDD
  bindings for the dependency baseline. They belong to that binary and are not
  shared support; see the developers' guide's reuse policy.
- `tests/dependency_floors.rs`, its `cases`, `kinds`, `offline`, and `worktree`
  child modules under `tests/dependency_floors/`, and
  `tests/support/dependency_floors.rs`: Drive
  `scripts/check-dependency-floors.sh` against a stub Cargo and fixture
  metadata, covering the floor comparison, dependency-table reporting, the
  offline guard, the worktree copy, and their diagnostics without a network
  fetch. The child modules belong to that binary and are not shared support.
- `tests/support/tested_examples.rs` and `tests/users_guide_examples.rs` with
  its `tests/users_guide_examples/loader.rs` and
  `tests/users_guide_examples/property.rs` child modules: Load the
  `<!-- tested-example: <identifier> -->` fences from `docs/users-guide.md` and
  exercise each marked command against recording stub `make` and `cargo`
  executables.
- `tests/stub.rs`: Keeps the generated test directory valid until real tests
  replace it.
- `tools/mold/`: Pins the supported `mold` release and archive checksums.
- `tools/cargo-deny/`: Pins the `cargo-deny` version that `make deny` and the
  hosted CI installer both read.
- `AGENTS.md`: Provides repository-specific working instructions for agents and
  contributors.
- `Cargo.toml`: Defines package metadata, dependencies, lint policy, and Cargo
  configuration.
- `LICENSE`: Records the project licence text.
- `Makefile`: Provides the public build, lint, test, coverage, and
  documentation validation commands.
- `README.md`: Introduces the project and gives the shortest useful
  getting-started path.
- `clippy.toml`: Configures Clippy lint behaviour that is not expressed
  directly in `Cargo.toml`.
- `codecov.yml`: Configures coverage reporting behaviour.
- `deny.toml`: Configures `cargo-deny`: the licence allow-list, the ban on
  wildcard requirements and unknown registries or Git sources, and the
  all-features graph. It never enables the advisories check, which stays with
  `make audit`.
- `rust-toolchain.toml`: Pins the Rust toolchain channel and required
  components.

## Ownership boundaries

- Keep generated source code under `src/`. Add modules below `src/` when a
  feature grows beyond a small entrypoint or crate root.
- Keep black-box integration tests and externally observable workflow tests
  under `tests/`.
- Keep reusable documentation under `docs/`. Update `docs/contents.md` whenever
  a documentation file is added, renamed, or removed.
- Keep build and validation entrypoints in `Makefile`; prefer adding or
  extending a Make target over documenting an ad hoc command.
- Keep continuous integration workflow changes under `.github/workflows/` and
  dependency-update policy under `.github/dependabot.yml`.
- Do not commit generated build output such as `target/`, coverage artefacts,
  or local editor state.

## Updating this document

Update this document when the repository gains a new top-level directory, a new
long-lived documentation category, a new workflow file, or a changed ownership
boundary that would otherwise make the tree misleading.

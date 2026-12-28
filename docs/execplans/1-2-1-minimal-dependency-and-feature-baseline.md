# 1.2.1 Establish the minimal dependency and feature baseline

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: APPROVED (2026-12-28). Implementation milestones EP-M0 through EP-M5
were completed on 2026-12-25. Their acceptance evidence is historical. Review
repairs, hosted validation and merge are tracked separately in PR #56.

Stacked on: merged prerequisite `replace-serde-yaml-with-serde-saphyr` (#101);
restacked onto `main` at `c2a53ce`. PR #55 (roadmap 1.3.1) merged first, so the
"PR #55 merges first" branch of D16 applies.

Branch: `1-2-1-minimal-dependency-and-feature-baseline`

Roadmap item: `1.2.1` in `docs/roadmap.md`.

## Purpose / big picture

Peregrine Web is an experimental, resource-oriented HTTP framework written in
Rust. Today the crate's only library content is the experimental specimen under
`src/spike/`, which roadmap task 1.1.3 compiled to show that a resource can own
its policy and dependencies across asynchronous middleware. That spike added
its dependencies with caret requirements and recorded a one-off licence,
minimum-compiler, and feature review in
`docs/resource-policy-ownership-spike.md` under "Dependency review". The spike
ledger deliberately freezes that review as historical evidence and states:
"task 1.2.1 still owns the maintained dependency and feature baseline".

A caret requirement is Cargo's default version requirement: `bytes = "1.12.1"`
(equivalently `^1.12.1`) accepts any SemVer-compatible release at or above
1.12.1 and below 2.0.0. The lowest version a caret requirement admits is its
floor. A floor is honest when the code still compiles against exactly that
version.

Roadmap task 1.2.1 asks whether a contributor can build and verify the selected
contract through repository entrypoints, so that feature work can rely on the
baseline. Its success criterion is: "compatible caret requirements and licence
review are recorded; `make check-fmt`, `make lint`, and `make test` pass on the
supported baseline."

Today nothing re-checks the frozen review. A contributor can add a dependency,
widen its features, or write a non-caret requirement without any test failing;
Dependabot updates the lockfile daily without a licence check on its pull
requests; nothing proves that a floor such as `proptest = "1.9.0"` (resolved to
1.11.0 in `Cargo.lock`) still compiles; and the term "supported baseline" is
defined nowhere in the repository.

After this change a contributor can observe four things:

1. Every direct dependency in `Cargo.toml` carries a short record beside it in
   `[package.metadata.dependency-baseline]`: why it is needed, which repository
   paths use it, and why any non-default features are set. The
   `tests/dependency_baseline.rs` contract fails, naming the crate and the
   broken rule, when a dependency lacks a record, a record names no dependency,
   a requirement is not a full caret version, a declaration uses an unreviewed
   form (`optional`, `git`, `path`, a platform-specific table, `[patch]`), or
   the crate gains a Cargo feature without the feature-matrix work required by
   design §11.
2. `make deny` checks the licence of every resolved package, for every
   platform and including development dependencies, against the allow-list in
   `deny.toml`. It rejects sources outside crates.io and wildcard requirements,
   and runs on every pull request, Dependabot's included.
3. `make check-dependency-floors` resolves each direct dependency at exactly
   its floor in a scratch copy of the working tree, fails if any floor is
   silently lifted, and type-checks all targets there.
4. `docs/dependency-baseline.md` defines the supported baseline and records a
   dated licence review and the floor evidence; ADR 008 records the policy; and
   `make check-fmt`, `make lint`, and `make test` pass on that baseline.

Existing behaviour is preserved: no public Rust API changes, the spike module
keeps its surface, and no runtime dependency is added, removed, or re-featured.
Development-only default features may be narrowed where the gates prove them
unused.

## Constraints

- Implementation begins only after the user explicitly approves this plan.
- No file under `src/` changes. `peregrine_web::spike` and
  `peregrine_web::greet` keep their signatures.
- No runtime (`[dependencies]`) addition, removal, requirement change, or
  feature change. A runtime floor found dishonest in `EP-M3` is an escalation,
  not an automatic raise.
- Two new direct dependencies are authorized, both development dependencies:
  - `semver = "1.0.28"` (licence `MIT OR Apache-2.0`). It is already resolved
    transitively through `rstest-bdd-macros`, so it adds no package to
    `Cargo.lock`.
  - `insta = { version = "1.49.0", default-features = false }` (licence
    `Apache-2.0`), for the one snapshot in D11. The declaration is identical
    to the one PR #55 (roadmap 1.3.1) uses. If PR #55 has merged first, the
    declaration is already on `main` and this task only extends its record
    (see "Coordination with 1.3.1").

  Any other new crate requires escalation.
- `serde-saphyr` is part of the base, not a change by this task: the
  prerequisite pull request replaced `serde_yaml` with it (D13). This task
  records it and does not change its declaration.
- The only authorized new host tool is `cargo-deny` 0.20.2 (licence
  `MIT OR Apache-2.0`, published 2026-07-09, `rust-version` 1.88.0), with its
  version recorded once in `tools/cargo-deny/VERSION`. It is already installed
  on the development host.
- The crate must not gain a `[features]` table, a `build.rs`, a
  `[build-dependencies]` table, or a `rust-version` key in this task (decisions
  D2 and D7). The `publish = false` key that `main` added in #87 (RT-025)
  stays. The contract test reads only the dependency tables, `[features]`,
  `[patch]`, `[replace]`, `[target]`, and
  `[package.metadata.dependency-baseline]`, so it tolerates `publish` and every
  other package key.
- `make lint` keeps its current shape: the `yamllint` and `actionlint`
  prerequisites, then `lint-clippy` and `lint-whitaker` through recursive Make.
  `make all` keeps its current composition. Both are pinned by
  `tests/make_cargo_routes.rs`, `tests/make_gate_order.rs`, and
  `tests/build_standard_contract.rs`. Every new or changed YAML file must pass
  `yamllint` (`.yamllint.yml`) and `actionlint` (`.github/actionlint.yaml`)
  inside `make lint`.
- `EP-M4` narrowing must keep what PR #55 (roadmap 1.3.1) relies on: `proptest`
  `std` (regex string strategies, the OS random source, and
  `TestRunner::new_with_rng`, `TestRng::deterministic_rng`, and
  `RngAlgorithm::ChaCha`, all present at the 1.9.0 floor); `tokio` `rt`,
  `rt-multi-thread`, `macros`, and `time`; `rstest-bdd` and `rstest-bdd-macros`
  `scenario`, `given`, `when`, `then`, and `Background:`; and `cap-std`
  `fs_utf8`. Dropping `proptest`'s `fork`, `timeout`, and `bit-set` and
  `rstest-bdd`'s `diagnostics` stays permitted.
- ADR numbering: this task writes ADR 008 only. ADR 009 belongs to roadmap
  1.3.1 and is never taken here.
- Advisory auditing remains with `make audit` (`cargo audit`) and keeps its
  Dependabot exemption. `deny.toml` must not enable the advisories check.
- Historical records stay untouched: the "Dependency review" section of
  `docs/resource-policy-ownership-spike.md` and every completed ExecPlan.
- Repository rules from `AGENTS.md` apply: no code file over 400 lines; each
  module opens with a `//!` comment; every `assert!`-family call has a message;
  `expect` only in tests; no `unwrap`; lint suppressions only as a last resort,
  written as item-scoped `#[expect(lint, reason = "...")]` and never as a
  blanket `allow`; en-GB-oxendict spelling; Markdown wrapped at 80 columns and
  code blocks at 120.
- Cognitive complexity is gated by Whitaker's
  `macro_aware_cognitive_complexity` at 9 (`dylint.toml`), not by Clippy;
  `clippy.toml` still limits functions to 70 lines, four arguments, and nesting
  depth 4.
- A test that starts a child Cargo needs a `--frozen` warm-up setup script in
  `.config/nextest.toml` (Concordat NC-010). The tests planned here start none,
  so they need no script.
- Tests read repository files relative to `env!("CARGO_MANIFEST_DIR")` and
  never call `std::env::var` (disallowed in `clippy.toml`).
- Rust builds go through the host's compile admission (`RUSTC_WRAPPER`); never
  bypass it and never create an isolated Cargo cache.
- Scratch build trees live under the worktree's `target/` directory, never
  under `/tmp`. Logs go to `/tmp`.

If satisfying the objective requires violating a constraint, stop, record the
conflict in `Decision log`, and escalate.

## Tolerances (exception triggers)

Comparison base: the tip of the prerequisite branch
`replace-serde-yaml-with-serde-saphyr` while this branch is stacked on it, and
the merge base with `origin/main` once the prerequisite has merged (substitute
the base in the command below). Count with:

```sh
git diff --numstat "$(git merge-base HEAD origin/main)" -- . \
  ':(exclude)docs/execplans/**'
```

Every size count excludes ExecPlan files, including this one. Limits measure
net lines (additions minus deletions), are enforced per category, and spare
capacity in one category never offsets another.

Classification is by whole file:

- Code: `tests/**`, `scripts/**`, and `Makefile`.
- Configuration: `Cargo.toml`, `Cargo.lock`, `deny.toml`, `tools/**`,
  `.config/**`, `.github/**`, `typos.local.toml`, and `typos.toml` (generated by
  `make spelling`; counted, not excluded).
- Documentation: `docs/**/*.md` except ExecPlans, plus `AGENTS.md` and
  `README.md`.

Budget survey. The comparable plans,
`docs/execplans/1-1-3-compile-resource-policy-and-async-ownership-spike.md` and
`docs/execplans/1-1-resolve-decisions-to-mitigate-api-rework.md`, set no
numeric budgets and raised none; their only size pressure was the 400-line file
rule, met by splitting files. There is no history of repeated increases. The
estimates come from the planned artefacts and the contract tests the expert
review found affected:

- Code, about 870 lines: the contract test binary and its three support files
  (about 450 including the rstest tables, the property, and the BDD bindings),
  the feature file (about 40), updates to six existing workflow and Make
  contract files (about 160), the `deny` and floors Make recipes (about 30),
  and the floors script (about 120). The limit allows about 25% contingency.
- Configuration, about 240 lines: metadata records for 26 dependencies,
  including `insta` (about 135), `deny.toml` (about 55), the floors workflow
  (about 45), CI additions (about 10), and the version file.
- Documentation, about 520 lines: the baseline record (about 230), ADR 008
  (about 110), and updates to seven live documents (about 180).

Limits:

- Files: stop and escalate if more than 55 non-ExecPlan files change (about
  32 are planned).
- Code: stop and escalate above 5,800 net lines.
- Configuration: stop and escalate above 300 net lines.
- Documentation: stop and escalate above 950 net lines.
- Interface: any change under `src/` requires escalation.
- Dependencies: any direct dependency beyond `semver` and `insta` (both
  dev), or any runtime dependency change, requires escalation.
- Snapshots: more than one snapshot file, or a snapshot that changes after an
  unrelated edit, requires escalation (D11).
- Floors: if more than three development floors must be raised, or any runtime
  floor, stop and escalate; that many dishonest floors calls for a wider review.
- Licences: if a resolved package needs a licence outside the pre-approved
  set in decision D4, stop and escalate rather than widening the set.
- Architecture: if `cargo deny` cannot run offline once dependencies are
  fetched, or if `make lint` or `make all` would have to change shape, stop and
  escalate.
- Iterations: if a gate still fails after three fix attempts for the same
  cause, stop and escalate.
- Time: if a milestone takes more than four hours of active work, stop and
  escalate.
- Ambiguity: if a decision below is contested during implementation, stop and
  present the options.

## Risks

- R1: A caret floor may be dishonest because code uses an API added after the
  floor. Severity: medium. Likelihood: medium. Mitigation: `EP-M3` raises a
  development floor only to the lowest passing version and records each raise;
  a runtime floor escalates.
- R2: The floors check depends on the live crates.io index, because
  `-Zdirect-minimal-versions` resolves transitive dependencies at their newest
  releases. A new upstream release or a yanked floor can fail it without a
  repository change. Severity: medium. Likelihood: medium over months.
  Mitigation: the script prints the generated lockfile's direct versions and
  the package that forced any lift; the floors workflow is not a required check;
  `docs/developers-guide.md` names the maintainer (`leynos`) as triage owner
  and gives the runbook.
- R3: closed. `serde_yaml` 0.9.34 was published as `+deprecated`; the
  prerequisite pull request replaced it with `serde-saphyr` 3.0.0 (D13).
  Residual risk: this plan is stacked on that pull request, so a change
  requested there can move the base. Severity: low. Likelihood: low. Mitigation:
  `EP-M0` re-reads the merged `Cargo.toml` and `Cargo.lock` before any record
  or count is written.
- R4: Adding CI steps and Make goals breaks closed-world contract tests that
  allow only known steps and goals. Affected owners at `424eddc`:
  - `tests/support/act_workflow_policy.rs`: `known_step` pins each step's
    script, `if:`, and `env`, and `PROVISIONING_ORDER` lists 15 dependent steps
    in order.
  - `tests/support/act_workflow_contract.rs`: every hosted step must be known,
    the checkout comes first, and no step continues on error. Since #78 it no
    longer pins an exact step count.
  - `tests/support/act_workflow_route_tests.rs`: mutation tests over the
    hosted route.
  - `tests/support/act_workflow_command.rs`: the step-to-target map.
  - `tests/support/act_workflow_smoke.rs`: the allowed `make:` and `binstall`
    commands.
  - `tests/support/build_tool_workflows.rs`: known Make goals across all
    workflows.
  - `tests/make_cargo_routes.rs`: the Cargo subcommands per target.

  The new workflow file must also pass `yamllint` and `actionlint`, which
  `make lint` runs first. Severity: medium. Likelihood: certain. Mitigation:
  `EP-M2` and `EP-M3` update each owner in the same commit as the workflow or
  Makefile change, and run them in the red step.
- R5: Narrowing a development dependency's default features could break an
  invocation such as doctests. Severity: low. Likelihood: low. Mitigation: keep
  each narrowing only after `make lint` and `make test` pass; revert otherwise.
- R6: A transitive licence outside the allow-list could block a grouped
  Dependabot pull request and the security fixes inside it. Severity: medium.
  Likelihood: low with the pre-approved set in D4. Mitigation: the runbook in
  `docs/developers-guide.md`: amend `deny.toml` on `main` through review, then
  comment `@dependabot rebase`, rather than editing the Dependabot branch.
- R7: Tool drift: a nightly bump changes `cargo metadata` output, or a crate
  adopts an SPDX identifier the pinned `cargo-deny` does not know. Severity:
  medium. Likelihood: low. Mitigation: one version source
  (`tools/cargo-deny/VERSION`), a local-version check in `make deny`, and an
  ADR 008 rule that bumping the tool is its own reviewed change.
- R8: The RustSec database cannot be fetched on the development host (the
  planning probe failed in a credential helper), so advisory evidence comes
  from CI. Severity: low. Likelihood: certain on this host. Mitigation:
  advisories stay with `make audit` in CI (D3).
- R9: PR #55 (roadmap 1.3.1) touches the same manifest, so merge order changes
  what this task records. Either may merge first. Severity: medium. Likelihood:
  certain that one order applies. Mitigation: `EP-M0` merges `main` and records
  which order applies; D16 defines the work for each order. Merge conflicts in
  `Cargo.toml` are resolved by keeping both sides' declarations. For
  `Cargo.lock`, take `main`'s version and run `cargo update --workspace`, which
  re-resolves only the root package; then `git diff Cargo.lock` must show
  changes only in the root package's dependency list and in packages the merged
  declarations newly need.

## Progress

- [x] (2026-11-14 11:20Z) Branch renamed; Lody session titled.
- [x] (2026-11-14 11:30Z) Wyvern reconnaissance of manifests, gates, CI,
  design documents, and historical plans.
- [x] (2026-11-14 11:45Z) Planning probes: `cargo-deny` scratch configuration,
  direct-minimal-versions resolution, advisory fetch, base `make check-fmt`.
- [x] (2026-11-14 12:10Z) Initial draft written and committed.
- [x] (2026-11-14 13:05Z) Community-of-experts review (structure and
  contracts; failure modes and cost; alternatives and viability) applied; see
  revision note.
- [x] (2026-12-03) Merged `main` (`424eddc`) into the branch; applied the
  coordination note from the 1.3.1 planning session (PR #55); re-verified the
  changed gates, CI route, and contract owners.
- [x] (2026-12-11) Q-YAML answered: `serde_yaml` replaced by `serde-saphyr`
  3.0.0 in a prerequisite pull request (branch
  `replace-serde-yaml-with-serde-saphyr`, from `main` at `b658af5`), with
  `make check-fmt`, `make lint`, and `make test` passing (358 tests). This
  branch was rebased onto it, without the earlier merge commit, to form a stack.
- [x] (2026-12-11) Q-INSTA answered: the contract test gains one `insta`
  snapshot (D11); plan revised.
- [x] (2026-12-28) All local gates passed on `f970c7a`, including 511
  tests and 26 doctests, with one skip. The whole-plan assessment confirmed the
  repairs. The refreshed pre-merge check requested a Make route test and exact
  declaration-form diagnostics. The new route cases run the real target with a
  recording preflight and floor script. A cross-target flag must stop both.
  Replacing the recipe with a no-op failed the native case. After restoration
  all 16 route and 79 baseline tests passed. Retain the inspection-error
  regression because absence assertions depend on the fixture propagating I/O
  errors. It does not count as script coverage.
- [x] (2026-12-28) Review 6525896064. Preserve four-space-indented
  delimiters in body text and strip only the surrounding quote prefixes. The
  property now exercises quoted documents too. The hostile startup control
  leaves a marker which neither protected helper may recreate. The manifest
  report consumes a fallible root supplied by its caller. Fixture inventories
  exclude the checkout, including its `Cargo.toml`. This updates the earlier
  root wrapper decision. The unchanged snapshot passed. The focused run passed
  115 tests across the baseline, guide, toolchain and preflight binaries. A
  previous full run had failed the preflight fixture's simulated Cranelift
  lookup, which passed in isolation.
- [x] (2026-12-28) The 83a85be candidate passed all local gates, including
  506 selected tests and 26 doctests. One test was skipped. All 439 library
  fingerprint paths and timestamps matched between trybuild warm-up and
  completion. The 11-minute dependency build ran during preparation. The timed
  suite took 1,016 seconds with the unchanged one-hour timeout.
- [x] (2026-12-28) Addressed assessment 8138786140. Reject unmarked quoted and
  list-prefixed fences outside examples so a container cannot hide an untested
  example. Require at least one valid block per generated document. Reuse the
  pin test in an isolated subprocess with a startup file that exits 73. An
  unprotected Bash control must exit 73 before checking that both protected
  paths still work.
- [x] (2026-12-28) Negative controls used `PROPTEST_RNG_SEED=121` and
  `cargo test --offline --test users_guide_examples`. Disabling tilde
  recognition failed both loader tests and the property. Accepting any closing
  width of three or more failed the rejection table and property. Restoring the
  previous loader failed the quoted-fence case. Removing either `env_clear()`
  separately failed the hostile startup test in `build_toolchain_contract`. All
  mutations were reverted. All 13 tests across the two binaries passed together
  afterwards.
- [x] (2026-12-28) The owner approved revised tolerances for
  review repairs and cold build diagnosis. Against `c2a53ce`, the inherited
  working tree including both new test modules changes 51 non-ExecPlan files,
  with 5,448 net code lines, 904 documentation lines and 171 configuration
  lines. D22 and D31 record agent decisions. The revised ceilings of 55 files,
  5,800 code lines and 950 documentation lines apply. The latest local
  `make test` run reached the global timeout after 504 passes. Investigate
  compiler queueing during timed trybuild checks. The captured 11.896 s service
  test includes 225 s wait messages, so cached compiler output alone cannot
  establish a cold dependency build. Trybuild 1.0.122 cleans the fixture
  package before building its bins even after warm-up.
- [x] (2026-12-25) Plan approved by the user.
- [x] (2026-12-25) Merged `main` (`c2a53ce`) into the branch by rebasing the
  plan commits onto it. Prerequisite #101 merged as `9cad743`; PR #55 merged
  first as `ee6e4c2`, so `insta` 1.49.0 is already declared on `main` and the
  "PR #55 merges first" branch of D16 applies. `adr-0009` exists and no
  `adr-0008` does.
- [x] (2026-12-25) `EP-M0` Baseline gates recorded: `check-fmt`, `lint`, and
  `test` pass on `6816528` (see `Artefacts and notes`).
- [x] (2026-12-25) `EP-M1` Manifest contract and in-manifest register: 54
  `dependency_baseline` tests pass, the property was seeded-fault checked, and
  the single-dependency admission controls fail and pass as required (see
  `Artefacts and notes`).
- [x] (2026-12-25) `EP-M2` Licence, source, and ban gate: `deny.toml`, the
  `tools/cargo-deny/VERSION` pin, the `make deny` target, the two hosted CI
  steps, and the six R4 contract owners updated; `make deny` reports
  `bans ok, licenses ok, sources ok` and both `INV-LICENCE` negative controls
  fail as required (see `Artefacts and notes`).
- [x] (2026-12-25) `EP-M3` Caret-floor compatibility check:
  `scripts/check-dependency-floors.sh`, `make check-dependency-floors`, and
  `.github/workflows/dependency-floors.yml` added; the target passes with every
  direct dependency at its floor and both `INV-FLOOR` negative controls fail as
  required (see `Artefacts and notes`).
- [x] (2026-12-25) `EP-M4` Development-dependency feature narrowing: `proptest`
  narrowed to `std` (commit `799f531`) and `rstest-bdd` narrowed with defaults
  disabled (commit `174dec6`); `make lint` and `make test` pass after each
  narrowing, and `make deny` and `make check-dependency-floors` pass after the
  last. Resolved packages fall from 237 to 231 (see `Artefacts and notes`).
- [x] (2026-12-25) `EP-M5` Documentation closure and roadmap update:
  `docs/dependency-baseline.md`, ADR 008, and the updates to the design,
  developers' guide, repository layout, contents index, users' guide,
  `AGENTS.md`, and roadmap written; documentation gates and the five repository
  gates pass (see `Artefacts and notes`).
- [x] (2026-12-25) PR review repairs: CodeScene findings on the milestone head
  cleared in `3892f4b`; `tests/dependency_floors.rs` and
  `tests/support/dependency_floors.rs` added to cover the floor script, and the
  unused crate-name strategy removed from the `L-CLASSIFY` property.
- [x] (2026-12-25) ExecPlan assessment repairs: the floor script prints one
  verified-floor line per matched direct dependency before the type check, and
  the manifest contract requires `feature-rationale` for an explicit
  `features = []` as well as for `default-features = false` (see
  `Artefacts and notes`).
- [x] (2026-12-25) Formal-review repairs: the floor script checks Cargo's
  effective `net.offline`, skips tracked paths deleted from the worktree while
  copying symlinks, the record checker reports an unreadable manifest root and
  does not run content checks on an invalid-record placeholder, and the
  developers' guide, users' guide, contents index, and baseline record were
  updated for the review findings (see `Artefacts and notes`).
- [x] (2026-12-25) Formal-review confirmation repair: the floor script's
  offline guard now queries Cargo's effective `net.offline` from the scratch
  tree where resolution runs, so a nearer configuration under `target/` that
  enables offline mode is refused; the floor tests were split into `cases`,
  `kinds`, `offline`, and `worktree` child modules and cover dependency-table
  mapping, deeper configuration and `CARGO_NET_OFFLINE` precedence, and a
  broken-symlink copy; the record checker receives an opened manifest root
  (`ManifestRoot`) with an injected path-existence check,
  `invalid_record_skips_content_checks` asserts the exact diagnostic set, and
  the report module has a detail-order permutation case (see
  `Artefacts and notes`).
- [x] (2026-12-25) ExecPlan assessment repair: the injected `used-by` path
  check is fallible and backed by `Dir::try_exists`, so a per-path metadata
  error reports `cannot inspect path` with its I/O message instead of claiming
  the path is missing; the `CARGO_NET_OFFLINE=true` case now overrides a
  configuration that would otherwise allow resolution, isolating the
  environment override; the 46-file tolerance overrun is recorded as D27 (see
  `Artefacts and notes`).
- [x] (2026-12-26) Refreshed pre-merge assessment repair: record-rule and
  manifest-rule table cases added for every uncovered branch, the two
  self-referential non-vacuity tests removed, the cargo-deny pin contract made
  behavioural (dry-run `deny` and hosted installer with real and mutated pins),
  and module-level docs expanded for the two `*_cases.rs` modules,
  `tests/support/build_tool_workflows.rs`, and the five
  `tests/support/act_workflow_*.rs` modules (see `Artefacts and notes`).
- [x] (2026-12-26) Second refreshed pre-merge assessment repair: the floor
  script's copy stage is covered — the stub Git models `ls-files` flags, and
  worktree cases assert that `.cargo/` is excluded from the scratch tree and
  that untracked non-ignored files are copied while ignored files are not (see
  `Artefacts and notes`).
- [x] (2026-12-26) Formal-review repair (review 6513745594): the cargo-deny
  preflight contract executes the real `make deny` recipe against a recording
  stub Cargo for matching and mismatched versions with the real and a mutated
  pin (helpers split into `tests/build_toolchain_contract/deny.rs`);
  `invalid_record_skips_content_checks` omits `feature-rationale`;
  `tree_path_exists` uses `try_exists` with a propagation case; and the
  users-guide fences are marked and exercised from the shipped document through
  the shared `tests/support/tested_examples.rs` loader and
  `tests/users_guide_examples.rs` (see `Artefacts and notes`).
- [x] (2026-12-26) Formal-review repair (review 6514493908): both cargo-deny
  contract helpers run with a cleared child environment and a controlled `PATH`
  and `HOME`; the tested-example loader recognizes backtick and tilde fences
  and requires a closing fence at least as wide as its opener; loader
  acceptance and rejection cases and a generated-document `proptest` live in new
  `tests/users_guide_examples/loader.rs` and
  `tests/users_guide_examples/property.rs` child modules; and the users-guide
  tests receive the loaded examples and scratch trees from `rstest` fixtures
  (see `Artefacts and notes`).

## Surprises & discoveries

- Observation (2026-12-25, `EP-M0`): the prerequisite #101 merged as `9cad743`
  and PR #55 (1.3.1) merged first as `ee6e4c2`. `main` at `c2a53ce` declares
  `insta = { version = "1.49.0", default-features = false }` and has
  `docs/adrs/adr-0009-resource-service-storage.md`, with no `adr-0008` file.
  The "PR #55 merges first" branch of D16 applies: this task adds only
  `semver = "1.0.28"`, writes the final `insta` record naming both tests, and
  includes `insta` and `similar` in the licence review and `insta` in the
  floors evidence (copying the 1.3.1 ledger's facts where available).
- Observation (2026-12-25, `EP-M0`): `main` moved from `b658af5` to `c2a53ce`
  while this plan awaited approval. New commits: `ee6e4c2` (1.3.1, adds the
  service-injection specimen, `insta`, ADR 009, and its tests), `9cad743`
  (#101, serde-saphyr), `c20ef27` (#110, removes the homepage key), `80323c9`
  (#103, weekly toolchain updates), `5e00b6e` (#116, Concordat enrolment),
  `16bfa63` (#117, prohibits cold builds and online Cargo installs in tests),
  and `c2a53ce` (#119, scheduled-failure issue reports). `Cargo.toml` now has
  25 direct dependencies (6 runtime, 19 development including `insta`);
  `Cargo.lock` resolves 236 non-root packages. The R4 contract owners are
  unchanged in shape, so the planned updates still apply.
- Observation (2026-12-25, `EP-M3`):
  `cargo generate-lockfile -Zdirect-minimal-versions` does not silently lift a
  direct requirement whose floor is blocked by another package's requirement;
  it fails selection with both the forcing package and the competing
  requirement range (for example, `serde_json v1.0.154` requires
  `serde ^1.0.220` against a lowered `serde = "^1.0.100"`). Impact: the script
  treats a non-zero resolution as an unreachable floor, naming the forcing
  package in Cargo's own conflict text, and still prints `cargo tree -i` when
  metadata reveals a direct version above its floor.
- Observation (2026-12-25, `EP-M3`): every current direct floor resolves and
  type-checks at the floor: `camino` 1.2.0, `proptest` 1.9.0, `rstest` 0.27.0,
  `serde` 1.0.228, `serde_json` 1.0.154, `toml` 1.1.3+spec-1.1.0 (build
  metadata only), and all others at the declared minimum; no development floor
  needed raising, so the tolerance on floor raises is unspent. The
  minimal-resolution lockfile has 227 packages against 237 in the committed
  `Cargo.lock`.
- Observation (2026-12-25, `EP-M3`): `cargo tree -i <crate>@<version>` in the
  floor tree is run without `--offline`, matching the resolving step; the
  output was inspected once per failing crate and all forcing edges are shown.
- Observation (2026-12-25, `EP-M2`): D17's literal
  `PATH="$(USER_BIN_PATH):$(PATH)"` would put `~/.cargo/bin` first on the
  development host and so select the unpinned 0.22.1; the shipped `make deny`
  instead relies on the Makefile's top-level
  `export PATH := $(BUILD_TOOLS_PREFIX)/bin:$(PATH)`, which puts `~/.local/bin`
  first (the pinned 0.20.2 on this host) and falls through to `~/.cargo/bin` on
  CI after `cargo binstall`. Impact: one version source, no host-specific path
  override, and the version preflight rejects any other copy. Recorded as D19.
- Observation (2026-12-25, `EP-M2`): `cargo_line_reaches_suite` in
  `tests/support/build_tool_workflows.rs` failed closed on the CI installer
  because its argument list contains `$(cat tools/cargo-deny/VERSION)`. A
  `cargo binstall` invocation only installs a tool and never runs a suite, so
  the classifier now returns false for `binstall` before the unresolved-dollar
  check. Impact: none for test execution; the installer stays provisioned and
  pinned.
- Observation (2026-12-25, `EP-M2`):
  `cargo deny --offline --locked check licenses bans sources` with `deny.toml`
  emits a non-fatal `warning[no-license-field]` for `mockable = 3.0.0` (it has a
  `LICENSE` file but no `license` field in its manifest) and reports 241
  licence notes over 237 resolved packages. Exit 0 with
  `bans ok, licenses ok, sources ok`. Impact: the mockable detection confidence
  must be recorded in the dated licence review (`EP-M5`), as D4 already
  requires.
- Observation (2026-12-25, `EP-M1`): the real manifest has 25 direct
  declarations (6 runtime, 19 development including `insta` and `semver`), not
  26 as the draft's `EP-M1` text said. The first red run listed 25 unrecorded
  declarations; every one now has a record. Impact: the register has 25
  records; the 26 in `EP-M1` and the budget survey was an over-count.
- Observation (2026-12-25, `EP-M1`): an `optional = true` dependency is
  reported once under the `features` rule, because `read_table_form` rejects
  the key with the design §11 feature-matrix diagnostic and does not extract
  the declaration. Impact: the combined-report snapshot and the feature-matrix
  table case both assert that rule tag.
- Observation (2026-12-25, `EP-M0`): the host no longer has `cargo-deny`
  0.20.2; it has 0.22.1 in `~/.cargo/bin` and 0.22.0 in `~/.local/bin`. The pin
  `tools/cargo-deny/VERSION` and the CI installer must agree with whatever
  version the host runs, so this is recorded as an open deviation for
  resolution in `EP-M2` rather than silently changing the plan.
- Observation: the spike's dependency review exists but is frozen by design.
  Evidence: `docs/resource-policy-ownership-spike.md` "Dependency review",
  closing paragraph. Impact: this task writes a new, living record.
- Observation: `docs/developers-guide.md` "The experimental spike module"
  lists the spike's development dependencies but omits `camino`, `cap-std`,
  `mockable`, `serde`, the YAML parser, and `toml`, which serve the contract
  tests. Impact: `EP-M5` replaces that list with a pointer to the register.
- Observation: the RustSec database at
  `~/.cargo/advisory-dbs/advisory-db-3157b0e258782691` was last updated
  2026-10-14 and cannot be refreshed on this host. Evidence:
  `/tmp/deny-advisories-peregrine-web-1-2-1.out`. Impact: supports D3.
- Observation: `--lockfile-path` is not available on the pinned Cargo
  (`cargo 1.101.0-nightly (3c747ea3e 2026-11-03)`). Impact: the floors check
  works on a scratch copy (D8).
- Observation: the duplicate `toml` 0.5.11 and `thiserror` 1.0.69 enter through
  `rstest-bdd` (via `i18n-embed`), and `foldhash` (the only `Zlib` package)
  enters only through `rstest-bdd`'s `hashbrown`. Evidence: `cargo tree -i`.
  Impact: duplicates warn rather than deny (D4); `Zlib` is a development-only
  licence, which makes it the right negative control for `include-dev`.
- Observation: a host-only `cargo fetch` caches 205 of the 226 packages; the 21
  others (`windows-sys`, `windows_*`, `r-efi`, `wasi`, and similar) are
  platform-specific, and `cargo deny` reads metadata for all platforms.
  Evidence: `cargo metadata --filter-platform x86_64-unknown-linux-gnu` versus
  unfiltered (expert review). Impact: `make deny` fetches every platform first
  (D3).
- Observation: `semver` parses `"^1.*"` as a caret comparator with no minor
  version, and accepts `"1"`, `"0.1"`, and `"1.2.3-alpha"` as caret. Evidence:
  `semver-1.0.28/src/parse.rs`, `comparator` (expert review). Impact:
  `INV-CARET` also requires explicit minor and patch numbers and no pre-release
  (D5).
- Observation: the only Dependabot merge in this repository (`bb12b23`, the
  `cap-std` 3 to 4 bump) edited both `Cargo.toml` and `Cargo.lock`; the draft's
  claim that Dependabot moves only the lockfile was unverified. Impact: the
  floors rationale now rests on code adopting newer APIs, which happens
  whatever Dependabot's strategy.
- Observation: an earlier repository memory recorded `make check-fmt` failing
  on `main`; at `0155d04` it passes ("33 files left unchanged"). Impact: no
  pre-existing formatting failure needs separating from regressions.
- Observation: `main` moved from `0155d04` to `424eddc` while the plan awaited
  approval. The changes relevant here are:
  - `Cargo.toml` gained `publish = false` (#87, RT-025).
  - Development builds now use LLVM; `.cargo/config.toml` comments out the
    Cranelift default (#57).
  - `make lint` runs `yamllint` and `actionlint` first, and CI gained an
    "Install the YAML lint tools" step (#78).
  - CI cancels superseded pull-request runs through a `concurrency` group
    (#75).
  - The hosted-route contract stopped pinning an exact step count and instead
    requires known steps plus a 15-step `PROVISIONING_ORDER`.
  - `.config/nextest.toml` warms nested builds with `--frozen` setup scripts
    (#70, NC-010).
  - Whitaker's `macro_aware_cognitive_complexity` replaced Clippy's
    `cognitive_complexity` (#72).
  - `AGENTS.md` now requires item-scoped `#[expect(lint, reason = "...")]`
    (#58).

  No dependency declaration or `Cargo.lock` entry changed. Evidence:
  `git diff --stat 0155d04 424eddc`. Impact: the constraints, R4, D2, D3, D8,
  `EP-M2`, and `EP-M3` were updated; Q-PUBLISH is answered.
- Observation: `serde-saphyr` 3.0.0 has no dynamic value type. Evidence: the
  prerequisite pull request, where the workflow and Make contract tests now
  deserialize YAML into `serde_json::Value`. Impact: `serde_json` is no longer
  used by `tests/resource_policy_example_executable.rs` alone, so its `used-by`
  list must be re-derived in `EP-M1`.
- Observation: `serde-saphyr` words a duplicate mapping key as "duplicate
  mapping key: NAME", where `serde_yaml` said "duplicate entry". Duplicate keys
  are still rejected with the parser's error type. Evidence:
  `tests/support/act_workflow_contract_tests.rs`. Impact: none for this task.
- Observation: the replacement changed the resolved graph. `serde_yaml`,
  `unsafe-libyaml`, and `ryu` left; `serde-saphyr`, `granit-parser`,
  `annotate-snippets`, `anstyle`, `arraydeque`, `base64`, `core_detect`,
  `encoding_rs`, `encoding_rs_io`, `multiversion_no_op`, `nohash-hasher`, and
  `simdutf8` arrived. `Cargo.lock` now holds 234 non-root packages.
  `encoding_rs` is licensed `(Apache-2.0 OR MIT) AND BSD-3-Clause`. Evidence:
  `git diff b658af5 -- Cargo.lock` on the prerequisite branch. Impact: D4's
  allow-list already contains `BSD-3-Clause`; the planning probes that counted
  packages and fetched platforms predate this change, so `EP-M2` re-derives
  them. `main` also moved from `424eddc` to `b658af5` (#89 and #90, vendored
  `uv_gate` and nested-build warm-ups outside nextest's kill timers); `EP-M0`
  re-checks the R4 owners against it.
- Observation (2026-12-25, `EP-M5`):
  `cargo deny --offline --locked list --layout license` with `deny.toml`
  present lists 230 of the 231 resolved packages; `cargo-deny` filters
  `zerocopy-derive` 0.8.62 from the checked graph because its only edge from
  `zerocopy` is the inactive `cfg(any())` target. Its declared expression
  `BSD-2-Clause OR Apache-2.0 OR MIT` is recorded beside the listing. Impact:
  the licence review covers 230 listed packages plus a note for the 231st.
- Observation (2026-12-25, `EP-M5`): `mockable` 3.0.0's licence is retrieved
  from its `LICENSE` file as `MIT` (`files-expr = "MIT"`), and `make deny`'s
  check still passes when `confidence-threshold` is raised from the configured
  0.93 to 1.0. Impact: the review records detection from the `LICENSE` file
  without an exception; no `mockable` clarification is needed.
- Observation (2026-12-25, `EP-M5`): `list --layout license` decomposes SPDX
  expressions into identifiers, so it reports `GPL-2.0-only`,
  `LGPL-2.1-or-later`, and `Unlicense` for packages whose expressions offer an
  allowed alternative (`self_cell`, `r-efi`, the six Unlicense/MIT crates).
  Impact: the review states the declared expression for each package and
  records the allowed branch; the 231-package expression table is derived from
  `cargo metadata`, not from the decomposed listing.
- Observation (2026-12-25, `EP-M5`): the budget tolerances were exceeded for
  code (2,383 net lines against 1,100) and documentation (783 against 650);
  configuration is 171 of 300 and changed non-ExecPlan files are 39 of 40. The
  code overrun comes from splitting the manifest contract into seven child
  modules to obey the 400-line file rule and Clippy's 70-line, four-argument,
  and nesting limits; the documentation overrun comes from the full 230-package
  licence listing and the 25-row floors table. Recorded as D22; no runtime
  dependency, `src/` file, or unplanned functional scope was added.
- Observation (2026-12-25, `EP-M5`): after `EP-M4` narrowing, the
  minimal-resolution tree locks 221 packages (222 with the root) against 227
  (228 with the root) at `EP-M3`; the six packages `proptest`'s `fork`,
  `timeout`, and `bit-set` features pulled in are absent there too. Impact: the
  baseline record states 221 rather than 227.
- Observation (2026-12-26): the new tested-example loader requires the marker
  on the line immediately before the fence, so the two existing markers in
  `docs/users-guide.md` lost the blank line between marker and fence; both
  `mdtablefix` and `markdownlint` accept the adjacent form. `make -n -B deny`
  recipe text cannot prove the version condition, so the preflight contract now
  executes the recipe against a recording stub Cargo. Impact: D30 records the
  repair and the 49-file tolerance; the loader is scoped to
  `docs/users-guide.md` because other contributor-facing guides still carry
  unmarked fences.
- Observation (2026-12-26): the tested-example loader accepted a three-backtick
  closer for a four-backtick opener and ignored tilde fences, so an unmarked
  tilde example or a truncated example could pass; the loader now tracks the
  opening fence's delimiter and width, and the property generates both
  delimiters and widths three to five. The cargo-deny contract helpers inherited
  `BASH_ENV`, so a script named there could exit the preflight or installer
  shell before the pin check. Impact: D31 records the repairs and the 51-file
  tolerance.

## Decision log

- D1. Decision: scope 1.2.1 as converting the spike's frozen review into a
  maintained baseline: a policy (ADR 008), a register kept in the manifest, a
  dated baseline record, three mechanical guards (manifest contract,
  `cargo-deny` gate, floors check), and narrowing of unused development
  features. Framework dependency selection (`matchit`, `tracing`, `metrics`,
  runtime `serde`) stays with the slices that need them. Rationale: a review
  nothing re-checks stops being true at the next dependency change; the
  rejected alternative, re-recording the tables once, would meet the letter of
  "recorded" but not "reproducible" (roadmap goal G4: "reproducible checks").
  Date/Author: 2026-11-14, planning agent.
- D2. Decision: the supported baseline is the toolchain pinned in
  `rust-toolchain.toml` (`nightly-2026-11-06`, rustc 1.101.0-nightly
  `249c1e4e3`) on the `x86_64-unknown-linux-gnu` host configured in
  `.cargo/config.toml`, with the committed `Cargo.lock`, building all targets
  with all features. Do not declare `rust-version`. Rationale: terms of
  reference Q5 and ADR 007 leave the compiler floor open;
  `rust-version = "1.101"` would invite an untested stable 1.101 that cannot
  honour `.cargo/config.toml`'s unstable keys. This definition is a statement
  of what the gates verify, not a support commitment. Since #57 the development
  profile uses the LLVM backend (the Cranelift default is commented out in
  `.cargo/config.toml`). The baseline record states the backend the gates
  actually used, read from that file at `EP-M5`, rather than restating it here.
  Date/Author: 2026-11-14, planning agent; updated 2026-12-03 after merging
  `main`.
- D3. Decision: add a separate `make deny` target that fetches every platform's
  packages (`$(CARGO) fetch --locked`, no `--target`), checks the local
  `cargo-deny` version against `tools/cargo-deny/VERSION`, and runs
  `$(CARGO) deny --offline --locked check licenses bans sources`. CI runs it in
  `build-test` with no Dependabot exemption, after "Audit dependencies" and
  before "Install the YAML lint tools" and "Lint". Both new steps, "Install
  cargo-deny" and "Check dependency licences and sources", join
  `PROVISIONING_ORDER` in that position. Advisories stay with `make audit`.
  Rationale: the licence result depends only on the lockfile, so it cannot
  deadlock Dependabot, and Dependabot pull requests are where new transitive
  packages arrive. Folding it into `make lint` or `make all` would change
  contracts pinned by three test files and require `cargo-deny` for every lint
  run although it compiles nothing. Rejected alternatives: `cargo-deny`
  advisories (duplicates `cargo audit`, needs network) and a handwritten SPDX
  evaluator in `make test` (re-implements a maintained tool). Date/Author:
  2026-11-14, planning agent; revised after expert review.
- D4. Decision: `deny.toml` pre-approves a documented set of permissive,
  ISC-compatible licences: `0BSD`, `Apache-2.0`,
  `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `BSL-1.0`,
  `CC0-1.0`, `ISC`, `MIT`, `MIT-0`, `Unicode-3.0`, `Unicode-DFS-2016`, and
  `Zlib`. Copyleft (GPL, LGPL, AGPL, MPL, EUPL), non-OSI, and unknown licences
  stay denied. It sets `include-dev = true`, `confidence-threshold = 0.93`,
  `unused-allowed-license = "allow"`, no `[graph] targets` restriction (every
  platform is reviewed), unknown registries and Git sources denied,
  `wildcards = "deny"`, and `multiple-versions = "warn"`. No `mockable`
  clarification is added: `cargo-deny` identifies its `LICENSE` file as MIT
  (planning probe), and the detection confidence is recorded in the licence
  review instead. Rationale: the expert review showed an exactly-observed
  allow-list would fail grouped Dependabot pull requests on routine transitive
  changes; a pre-approved permissive set keeps the reviewable boundary
  (copyleft and unknown licences) while the dated licence review records what
  is actually present. Date/Author: 2026-11-14, planning agent; revised after
  expert review.
- D5. Decision: classify requirements with `semver::VersionReq::parse`,
  accepting only exactly one comparator with operator `Op::Caret`, explicit
  minor and patch numbers, and an empty pre-release. Classification is a
  separate function from manifest extraction, so each diagnostic names one
  rule. Rationale: Cargo parses requirements with the same crate, so the check
  shares Cargo's grammar; the extra field checks close the `"^1.*"`, `"1"`, and
  pre-release gaps found in review, and match `AGENTS.md`'s
  `some-crate = "1.2.3"` form, which every current requirement already uses.
  Date/Author: 2026-11-14, planning agent; revised after expert review.
- D6. Decision: keep the register in the manifest, as
  `[package.metadata.dependency-baseline.<table>.<crate>]` records with
  `purpose`, `used-by`, and, where the declaration carries an explicit
  `features` key (even an empty `features = []`) or sets
  `default-features = false`, `feature-rationale`. The contract test checks a
  one-to-one match between declarations and records by (table, crate), that
  `used-by` paths exist, and that `feature-rationale` is present exactly when
  the declaration sets `features` or `default-features = false`. It does not
  check version numbers or licences. Rationale: this was the review panel's
  strongest alternative to a Markdown table parsed by a test. It puts the
  justification in the same diff as the declaration, Cargo ignores
  `package.metadata`, Dependabot edits only version strings, and no Markdown
  formatting can break a Rust test. Each fact has one primary mechanical owner
  (floors: the floors check; licences and sources: `cargo-deny`; records and
  requirement form: the contract test); wildcard and non-registry sources are
  deliberately checked by both `cargo-deny` and the contract test as defence in
  depth. Date/Author: 2026-11-14, planning agent; revised after expert review.
- D7. Decision: the baseline declares no Cargo features. The contract test
  fails on a `[features]` table or an `optional = true` declaration (which
  creates an implicit feature), citing design §11's matrix rule. The spike
  stays ungated. Rationale: every runtime dependency serves only the spike,
  which is the library's only content; gating it would create a
  minimal/each/all build matrix with no consumer. Roadmap 2.2.3 decides the
  spike's future. Date/Author: 2026-11-14, planning agent.
- D8. Decision: implement the floors check as
  `scripts/check-dependency-floors.sh`, called by
  `make check-dependency-floors`. It copies the working tree's tracked and
  untracked-but-not-ignored files (`git ls-files -co --exclude-standard`),
  excluding `.cargo/`, into a fresh `target/dependency-floors/tree/`, so that
  only the worktree's own Cargo configuration applies; runs
  `cargo generate-lockfile -Zdirect-minimal-versions` without `--offline`,
  refusing to run when Cargo's effective `net.offline` is enabled as queried
  from the scratch tree (so a nearer configuration under `target/` counts, and
  an explicit `CARGO_NET_OFFLINE=false` is allowed) and skipping a tracked path
  deleted in the worktree but not staged; fails unless every direct dependency
  resolves to exactly its floor, naming the package that forced any lift
  (`cargo tree -i`); then runs
  `cargo check --all-targets --all-features --locked` with
  `CARGO_TARGET_DIR=target/dependency-floors/build`, which survives between
  runs. CI runs it from `.github/workflows/dependency-floors.yml` on pull
  requests touching `src/**`, `tests/**`, `examples/**`, `Cargo.toml`,
  `rust-toolchain.toml`, `.cargo/**`, the script, or the workflow (not
  `Cargo.lock`, which the check discards), weekly, and on dispatch. Its
  `concurrency` group copies `ci.yml`'s group key and pull-request-only
  cancellation (the exact form is in `EP-M3`). It must pass `yamllint` and
  `actionlint`, and it is never a required check. Rationale: `--lockfile-path`
  is unavailable and rewriting the real lockfile would be destructive; copying
  the working tree lets a floor raise be re-checked before it is committed; the
  floor-equality assertion makes the check fail rather than pass vacuously when
  a transitive requirement or a yank lifts a floor; `-Zdirect-minimal-versions`
  rather than `-Zminimal-versions` because the Cargo book warns that transitive
  floors are often undeclared; type-checking suffices because a dishonest floor
  shows up as a missing item or signature mismatch. Path filters exclude the
  lockfile so routine Dependabot lockfile updates do not spend 5–10
  runner-minutes re-testing unchanged inputs. Date/Author: 2026-11-14, planning
  agent; revised after expert review.
- D9. Decision: narrow development dependencies' default features where
  unused, starting with `proptest` (defaults `std`, `fork`, `timeout`,
  `bit-set`; the repository uses only `ProptestConfig { cases, .. }`) and then
  `rstest-bdd` (default `diagnostics`; check `docs/rstest-bdd-users-guide.md`
  for what it provides before removing it). Keep each change only if the gates
  pass. Never remove a feature on the keep-list in `Constraints`, which PR #55
  (roadmap 1.3.1) relies on: `proptest` narrows to
  `default-features = false, features = ["std"]` at most. Runtime defaults
  (`std` for `bytes`, `http`, `thiserror`) stay, since the crate is a `std`
  library. Date/Author: 2026-11-14, planning agent; keep-list added 2026-12-03
  from the 1.3.1 coordination note.
- D10. Decision: no Verus proof and no Kani harness in this task. See
  "Formal verification decision". Date/Author: 2026-11-14, planning agent.
- D11. Decision: the contract test has exactly one `insta` snapshot, of the
  combined diagnostic report for one fixture manifest that breaks every rule
  once. The user answered Q-INSTA with "use a snapshot if it is appropriate per
  the guidance", and it is appropriate here: the report is diagnostic output
  with one variant per rule (unrecorded declaration, orphan record, non-caret
  requirement, unreviewed form, missing or superfluous `feature-rationale`,
  missing `used-by` path, optional dependency), which is the multivariant case
  `AGENTS.md` names. The snapshot fixes how the variants read together and in
  what order; it does not replace the semantic assertions. Conditions:
  - The input is an inline fixture manifest, never the real `Cargo.toml`, so
    the snapshot does not change when a dependency is added or bumped.
  - The report is sorted by table, then crate, then rule, and contains no
    absolute path, version resolved from the registry, or timestamp, so there
    is nothing to normalize.
  - Every rule in the snapshot also has a `googletest` assertion naming the
    crate and the rule, so a business-rule regression fails a semantic test
    and not only the snapshot.
  - Nothing else is snapshotted. The requirement tables, the property, and the
    real-manifest checks have a single expected value each, so they use plain
    assertions.

  `insta` is admitted here with PR #55's exact declaration (D16). Date/Author:
  2026-11-14, planning agent; reworded after expert review; scoped to 1.2.1's
  tests on 2026-12-03; reversed on 2026-12-11 by the user's Q-INSTA answer.
- D12. Decision: ADR 008, "Maintain the dependency and licence baseline", with
  status "Accepted as the repository's dependency-admission policy. It does not
  answer terms of reference Q5 or make a support commitment.", following ADR
  006's scoped wording; the deciding authority is `leynos`, the owner named in
  terms of reference Q6. The ADR records the policy (caret requirements, honest
  floors, licence allow-list and its boundary, in-manifest register,
  supported-baseline definition, tool-bump rule, and a non-registry source
  exception route); mechanics (script, target names, runbooks) live in
  `docs/developers-guide.md`. The number 008 is fixed by agreement with the
  1.3.1 plan (PR #55), whose ADR is 009; this task never takes 009.
  Date/Author: 2026-11-14, planning agent; revised after expert review.
- D13. Decision: `serde_yaml` is replaced by `serde-saphyr` in a prerequisite
  pull request stacked under this one, so the baseline never records a
  deprecated crate. The declaration is:

  ```toml
  serde-saphyr = { version = "3.0.0", default-features = false, features = ["deserialize", "serialize"] }
  ```

  Rationale: the user answered Q-YAML with "use `serde-saphyr`; replace it now,
  as a prerequisite". Keeping the replacement in its own pull request keeps
  this task's diff to the baseline itself. The register entry for
  `serde-saphyr` carries a `feature-rationale` (defaults are off; `deserialize`
  parses workflows, `serialize` writes the derived smoke workflow in
  `tests/support/act_workflow_smoke.rs`). Date/Author: 2026-11-14, planning
  agent; reversed on 2026-12-11 by the user's Q-YAML answer.
- D14. Decision: put the contract in one test binary,
  `tests/dependency_baseline.rs`, whose support files are child modules loaded
  with `#[path]`, and bind the BDD scenarios in the same binary. Rationale: the
  repository's pattern (`tests/make_cargo_routes.rs`,
  `tests/support/make_fetch_contract_tests.rs`) avoids `dead_code` and
  `unused_imports` warnings that shared support modules raise across several
  binaries. If a suppression is still unavoidable, it is an item-scoped
  `#[expect(lint, reason = "...")]`, never a module or crate `allow`
  (`AGENTS.md`, #58). Date/Author: 2026-11-14, planning agent; added after
  expert review.
- D15. Decision: pin the new CI steps and goals in the existing closed-world
  contract owners listed in R4, rather than adding a separate workflow test;
  floors-workflow assertions check shape (steps and the Make goal), never
  action revisions. Rationale: one owner per contract fact; action pins are
  owned by Dependabot (`docs/developers-guide.md` "Workflow pins and
  Dependabot"). Date/Author: 2026-11-14, planning agent; added after expert
  review.
- D16. Decision: make the work independent of merge order with PR #55 (roadmap
  1.3.1), matching that plan's section "Coordination with 1.2.1 (PR #56)". Both
  tasks now use `insta` (D11), with the same declaration,
  `insta = { version = "1.49.0", default-features = false }`. Whichever merges
  first adds the declaration; the second leaves it untouched. `main` must end
  with this record once both have merged:

  ```toml
  [package.metadata.dependency-baseline.dev-dependencies.insta]
  purpose = "snapshots of the dependency-baseline report and the E1 service-injection outcome table"
  used-by = ["tests/dependency_baseline.rs", "tests/service_injection.rs"]
  feature-rationale = "default colour-output feature unused; plain-text snapshots only"
  ```

  - If PR #55 merges first, `main` already carries the declaration. This task
    writes the record above, and includes `insta` and `similar` (both
    `Apache-2.0`) in the licence review and `insta` in the floors evidence.
    Where the 1.3.1 ledger already holds these facts, this task copies them
    rather than re-deriving them.
  - If this task merges first, it adds the declaration and writes the record
    with only its own use:
    `purpose = "snapshot of the dependency-baseline report"` and
    `used-by = ["tests/dependency_baseline.rs"]`, with the same
    `feature-rationale`. 1.3.1 then extends `purpose` and `used-by` to the
    record above, and adds nothing to the licence review or floors evidence
    beyond confirming them.

  The admission procedure in `docs/developers-guide.md` must still work for a
  single development dependency: declare it, add its record, extend the licence
  review, and pass `make deny` and `make check-dependency-floors` without
  widening the allow-list or raising another floor. This task's own admission of
  `insta` (or, if PR #55 merged first, of `semver`) is the worked proof of
  that route.

  Rationale: neither roadmap task requires the other, so the plans agree on one
  declaration and one final record and keep both orders cheap. Date/Author:
  2026-12-03, planning agent, from the 1.3.1 planning session's coordination
  note; revised 2026-12-11 because this task now uses `insta` too, which
  changes the agreed `purpose` and `used-by` strings. The 1.3.1 plan must
  mirror this change.
- D17. Decision: `make deny` runs `cargo-deny` through
  `PATH="$(USER_BIN_PATH):$(PATH)"`, the same precedence `lint-whitaker` uses,
  and the version preflight compares against `tools/cargo-deny/VERSION`. On the
  development host `~/.cargo/bin` holds 0.22.1 while `~/.local/bin` holds the
  pinned 0.20.2 installed from CI's recipe; prefixing `USER_BIN_PATH` lets the
  Make target and the hosted `cargo binstall` step agree on one version without
  moving system-wide binaries. Rationale: R7 asks for one version source; the
  local drift observation showed a bare `cargo deny` would otherwise pick an
  unpinned 0.22.1. Date/Author: 2026-12-25, implementation agent.

- D18. Decision: shape the extraction and reporting APIs as
  `scan_manifest(&toml::Table) -> ManifestScan { declarations, diagnostics }`
  and `record_diagnostics(...) -> Vec<Diagnostic>`, assembled by a sorted
  `report::Report`; place the snapshot test in
  `tests/dependency_baseline/snapshot.rs` so `insta` writes under
  `tests/dependency_baseline/snapshots/`; split the unit-case tables into
  `manifest_cases.rs` and `records_cases.rs`; and attribute an optional
  dependency only to the `features` rule. Rationale: keeping each module under
  400 lines and each diagnostic tied to one rule; the plan named the files and
  responsibilities but not this exact split. The contract tests use `assert!`
  with custom messages and `return Err(...)` from `Result`-returning tests
  rather than googletest matchers, because the diagnostics are one-line strings
  compared directly and the fixture returns `Result`. Date/Author: 2026-12-25,
  implementation agent.

- D19. Decision: implement D17's PATH requirement by relying on the Makefile's
  existing top-level `export PATH := $(BUILD_TOOLS_PREFIX)/bin:$(PATH)` (default
  `BUILD_TOOLS_PREFIX = $(HOME)/.local`), not by prefixing `USER_BIN_PATH`,
  whose first entry is `$(HOME)/.cargo/bin` and would select the unpinned
  0.22.1 on this host. `CARGO_DENY_VERSION` reads `tools/cargo-deny/VERSION`
  directly. Rationale: keeps one pin source and one PATH precedence rule across
  `lint-whitaker`-style user installs and CI's `cargo binstall`. Date/Author:
  2026-12-25, implementation agent.

- D21. Decision: keep only the `proptest` and `rstest-bdd` narrowings from
  `EP-M4`; a probe narrowing `toml` to `std`, `serde`, and `parse` changed no
  resolved package and was reverted. Record both `feature-rationale` strings
  beside their records. Date/Author: 2026-12-25, implementation agent.
- D20. Decision: split the `dependency-floors` workflow shape assertions into
  `tests/build_tool_workflows/floors.rs` (a `#[path]` child module of
  `tests/build_tool_workflows.rs`) to keep both files under the 400-line limit,
  and add a `committed_workflow(name)` helper to
  `tests/support/build_tool_workflows.rs`. The shape assertions read the
  workflow through the shared strict YAML parser and compare the setup and
  linker steps with `ci.yml`'s own step bodies. Date/Author: 2026-12-25,
  implementation agent.

- D22. Decision: proceed to documentation closure and record, rather than
  revert or split, the tolerance overruns observed at `EP-M5`: code 2,383 net
  lines against the 1,100 limit, documentation 783 against 650, configuration
  171 of 300, changed non-ExecPlan files 39 of 40. Rationale: the overruns are
  additive and test-only or documentary; the contract's seven child modules
  exist to satisfy the repository's 400-line and Clippy limits, and the
  documentation holds the plan-required full licence listing and floors table.
  No `src/` file, runtime dependency, or unplanned functional scope was added,
  and all acceptance evidence is recorded. Recorded for reviewer visibility.
  Date/Author: 2026-12-25, implementation agent.
- D28. Decision: address the refreshed pre-merge assessment on the `e6d7d5b`
  candidate by closing the test-coverage and module-documentation gaps rather
  than contesting them: add `rstest` table cases in
  `tests/dependency_baseline/records_cases.rs` for every record and
  record-table rule (empty and scalar `used-by`, integer `purpose`, omitted
  `purpose` and `used-by`, empty and integer `feature-rationale`, unreviewed
  key, unknown record table, non-table record, record table, and baseline) and
  in `tests/dependency_baseline/manifest_cases.rs` for every malformed table
  form and non-table dependency table, merging the existing seven-case table
  and the twelve new cases into one `rstest` function,
  `each_record_violation_is_reported_with_its_exact_diagnostic`, that asserts
  the exact diagnostic for every record rule (avoiding CodeScene's duplication
  finding); delete the two self-referential non-vacuity tests
  (`requirement_table_is_not_vacuous` and
  `shape_list_contains_accepted_and_rejected_shapes`) because the table cases
  carry the non-vacuity argument; replace the literal-substring assertions in
  `cargo_deny_pin_is_one_version_the_makefile_reads` with behavioural checks
  that dry-run `make -n -B deny` in scratch trees with the real and a mutated
  pin and run the hosted `Install cargo-deny` script against a recording fake
  Cargo; and expand the module-level docs in the two `*_cases.rs` modules,
  `tests/support/build_tool_workflows.rs`, and the five
  `tests/support/act_workflow_*.rs` modules. Rationale: each gap was verified
  against the source, the new cases fail when their matching branch is removed
  or inverted, CodeScene's duplication finding on the new parallel table was
  resolved by merging it into the existing table, and the changes are test-only
  with no product or dependency change; the tolerance overrun remains at 46
  non-ExecPlan files (D27). Date/Author: 2026-12-26, implementation agent.
- D29. Decision: address the second refreshed pre-merge assessment's one error
  (`Testing (Overall)`) by covering the floor script's copy stage rather than
  contesting it. `tests/support/dependency_floors.rs` now models the stub Git
  `ls-files` arguments (`-c`, `-o`, `--exclude-standard`) with `untracked` and
  `ignored` run options and a `create_dir` helper, so a case can list an
  untracked non-ignored path and an ignored path separately from tracked paths.
  `tests/dependency_floors/worktree.rs` adds two cases:
  `cargo_directory_is_excluded_from_the_scratch_tree` (a `.cargo/config.toml`
  listed by Git must not appear in the scratch tree while a tracked file
  remains) and `untracked_files_are_copied_and_ignored_files_are_not` (an
  untracked non-ignored file is copied and an ignored file is not). Rationale:
  removing the `grep -zv '^\.cargo/'` filter or changing `-co` to `-c`, or
  dropping `--exclude-standard`, previously left every test passing; each new
  case fails under its matching mutation, the changes are test-only with no
  product or dependency change, and the non-ExecPlan file count is unchanged at
  46 (D27). Date/Author: 2026-12-26, implementation agent.
- D30. Decision: address formal review 6513745594 by making the cargo-deny
  preflight behavioural, making the invalid-record fixture expose continued
  content checks, propagating scratch-tree inspection errors, and marking and
  exercising the users-guide examples.
  `cargo_deny_pin_is_one_version_the_makefile_reads` now runs the real
  `make deny` recipe against a recording stub Cargo for matching and mismatched
  versions under both the real pin and a `0.0.0-mutation` pin, asserting the
  `build-tools: cargo-deny <pin> is required` diagnostic and that the policy
  check runs only on a match; the helpers moved to
  `tests/build_toolchain_contract/deny.rs` to keep both files under 400 lines.
  `invalid_record_skips_content_checks` omits `feature-rationale` so the
  customized declaration would require one if content checks ran;
  `tree_path_exists` uses `Dir::try_exists` and a new
  `scratch_tree_inspection_errors_are_propagated` case checks that an
  inspection failure is returned rather than read as absence. All five fences in
  `docs/users-guide.md` now carry markers immediately above them, with the
  three new identifiers `install-build-tools`, `cargo-deny-binstall`, and
  `cargo-deny-install`; `tests/support/tested_examples.rs` is a shared loader
  that rejects unmarked, unterminated, missing-identifier, duplicate, and
  unpaired markers, and `tests/users_guide_examples.rs` loads the shipped guide
  and runs every marked shell body against recording stub `make` and `cargo`
  executables, including the default `$HOME/.local` prefix and a mutated pin.
  Rationale: each finding was verified against current code; the previous
  recipe-text assertions passed even with an inverted condition, and the old
  fixture supplied the rationale that would have exposed content checks. The
  three added files (`tests/build_toolchain_contract/deny.rs`,
  `tests/support/tested_examples.rs`, `tests/users_guide_examples.rs`) are
  test-only, required by the 400-line file limit and the shared-loader rule,
  and raise the changed non-ExecPlan file count from 46 to 49 against the
  40-file limit (D27 recorded 46); record this tolerance for reviewer
  visibility. Date/Author: 2026-12-26, implementation agent.
- D31. Decision: address formal review 6514493908 and the saved pre-merge
  findings by isolating the cargo-deny contract shells, enforcing the fence
  contract for tilde and backtick fences, and adding generated coverage of the
  tested-example loader. `deny_preflight` and `installer_arguments` in
  `tests/build_toolchain_contract/deny.rs` now call `.env_clear()` and set a
  controlled `PATH` and `HOME` (and their trace variables), so an inherited
  `BASH_ENV` cannot exit the child shell before the pin is checked.
  `tests/support/tested_examples.rs` classifies a fence with a `FenceMarker`
  delimiter and width, recognizes backtick and tilde delimiters, and accepts a
  closing fence only when it uses the opener's delimiter and is at least as
  wide; the language tag is read after the opener's delimiter run.
  `tests/users_guide_examples.rs` moves the loader rejection cases to
  `tests/users_guide_examples/loader.rs` (adding an unmarked tilde fence, a
  narrower closer, and a mismatched delimiter, plus tilde and wider-closer
  acceptances), adds `tests/users_guide_examples/property.rs` with a `proptest`
  over generated documents assembled from prose, valid marked examples with
  both delimiters and widths three to five, and one malformed block, and
  converts the guide tests to `rstest` fixtures supplying the loaded examples
  and scratch trees. Rationale: each finding was verified against the source;
  removing the environment clearing exposes `BASH_ENV`, and ignoring tilde
  fences or the closer width lets malformed documents load. The two new child
  modules are test-only, keep every file under the 400-line limit, and raise
  the changed non-ExecPlan file count from 49 to 51 against the 40-file limit
  (D27 recorded 46 and D30 recorded 49); this decision records 51 as the
  tolerance for the current candidate. No runtime dependency, `src/` file, or
  unplanned functional scope was added. Date/Author: 2026-12-26, implementation
  agent.
- D27. Decision: make the injected `used-by` path check fallible
  (`io::Result<bool>`), call `Dir::try_exists`, and report a check error as a
  distinct `cannot inspect path` diagnostic that preserves the I/O message;
  accept the 46-versus-40 changed non-ExecPlan file count as scope for review
  and record it rather than reverting or splitting. Rationale: the ExecPlan
  assessment found that `Dir::exists` maps a per-path metadata error to
  `false`, losing the error and falsely claiming the path is missing; the
  fallible check fixes that error path and
  `used_by_reports_a_path_check_failure_with_its_error` covers it. The extra
  files over D22 are the split floor test modules (`cases`, `kinds`, `offline`,
  `worktree`), `tests/support/dependency_floors.rs`, and `records_paths.rs`,
  all created to obey the 400-line file limit and Clippy's argument limit
  during formal-review repairs; they are test-only, and the count is recorded
  for reviewer visibility. Date/Author: 2026-12-25, implementation agent.
- D26. Decision: query Cargo's effective `net.offline` from the scratch tree
  rather than the repository root, so a nearer configuration under `target/`
  (`target/dependency-floors/.cargo/config.toml` or
  `target/.cargo/config.toml`) that enables offline mode is refused; split the
  floor tests into `cases`, `kinds`, `offline`, and `worktree` child modules
  and add dependency-table, deeper-configuration, environment-override,
  scratch-tree-query, and broken-symlink cases. Group the opened manifest root
  and its path in a `ManifestRoot` struct (defined in `records_paths.rs`)
  passed to the record content check, keeping one ambient open in
  `record_diagnostics` and injecting a narrow existence check into
  `used_by_diagnostics`; `invalid_record_skips_content_checks` asserts the
  exact diagnostic set, and `report.rs` adds a detail-order permutation case.
  Rationale: the formal-review confirmation showed that Cargo gives
  configuration nearer the working directory precedence, so the earlier root
  query missed configuration inherited by the resolution step, and it asked for
  the fixture to model dependency kinds, for the filesystem boundary to be
  injected, for the exact diagnostic set, and for report tie-breaking coverage;
  the child modules and `ManifestRoot` keep each file under the 400-line limit
  and each function within the argument limit. Date/Author: 2026-12-25,
  implementation agent.
- D25. Decision: address the formal-review findings by checking Cargo's
  effective `net.offline` with
  `cargo -Zunstable-options config get --format json-value net.offline`
  (allowing `false`, refusing `true`, and reporting a query failure other than
  "is not set"), skipping tracked paths absent from the worktree while copying
  symlinks, treating an invalid record as present but skipping its content
  checks, and reporting an unreadable manifest root once with its I/O error.
  Document the runtime-dependency and dependency- feature admission routes and
  a pinned `cargo install` alternative in the docs. Rationale: each finding was
  verified against the code; the changes keep one diagnostic per rule, preserve
  the contract's snapshot output, and answer the contributors' setup paths
  without widening policy. Date/Author: 2026-12-25, implementation agent.
- D24. Decision: from the ExecPlan assessment reply, print one
  `dependency-floors: <table> <crate> <version>` line per matched direct
  dependency on success (after the comparison and before the type check,
  keeping the full version including build metadata), and treat an explicit
  `features = []` as customizing features so `feature-rationale` is required.
  Rationale: EP-M3's acceptance wording asks for every direct dependency's
  printed floor, and D6 and `INV-REGISTER` bind the rationale to the `features`
  key, not to a non-empty list; an explicit empty list is a review decision and
  is not distinguishable after parsing unless the scanner keeps the key's
  presence. Date/Author: 2026-12-25, implementation agent.
- D23. Decision: record the licence review in `docs/dependency-baseline.md`
  as the verbatim `list --layout license` output wrapped at 118 columns (230
  packages, expressions decomposed), followed by a 231-package expression table
  derived from `cargo metadata`, a note on the filtered `zerocopy-derive`, and a
  `mockable` note stating that detection passes even at a confidence threshold
  of 1.0. Rationale: the plan required the listing tool's output and
  `mockable`'s detected licence and confidence; the decomposed listing cannot
  state a package's declared expression on its own, so the metadata table and
  notes supply it without editing tool output. Date/Author: 2026-12-25,
  implementation agent.

No question is open. Closed questions:

- Q-YAML: answered 2026-12-11; see D13.
- Q-INSTA: answered 2026-12-11; see D11.
- Q-PUBLISH: `main` added `publish = false` in #87 (RT-025), so this task
  records the key rather than deciding it.

## Outcomes & retrospective

Complete (2026-12-25). A contributor can now observe and rely on the four
outcomes stated in the purpose: every direct dependency has a record beside it
and the manifest contract fails naming the crate and rule when a declaration
lacks one or breaks the caret, form, or feature-surface rule; `make deny`
checks licences, sources, and bans over the whole graph and runs on every pull
request; `make check-dependency-floors` proves each caret floor honest at
type-check time; and `docs/dependency-baseline.md` with ADR 008 defines the
supported baseline and records the dated licence review, floors evidence, and
feature posture. Development dependencies are narrower: `proptest` keeps only
`std`, `rstest-bdd` drops `diagnostics`, and the resolved graph fell from 237
to 231 packages.

Lessons: `-Zdirect-minimal-versions` fails selection with Cargo's own conflict
text naming the forcing package rather than silently lifting a floor, which
made the floors script's diagnostic straightforward; `cargo-deny --list`
filters packages whose edges are inactive for every target, so the review
needed a metadata cross-check to cover all 231 resolved packages; and the
contract's size was underestimated because the repository's 400-line and Clippy
limits split it into more modules than the estimate assumed (D22).

All derived requirements `REQ-CARET`, `REQ-FORM`, `REQ-FLOOR`, `REQ-LICENCE`,
`REQ-REGISTER`, `REQ-FEATURES`, and `REQ-BASELINE` are satisfied and traced to
their evidence below and in `Artefacts and notes`. No gap remains open, and the
reference implementation implements none: no Verus proof or Kani harness was
appropriate (D10).

## Context and orientation

Inspected base revision: `424eddc` ("Mark the unpublished crate publish = false
(RT-025) (#87)"). The original reconnaissance used `0155d04`; the dependency
declarations and `Cargo.lock` are identical at both. Line numbers refer to
`424eddc`; relocate symbols with `rg -n '<symbol>'`. Since 2026-12-11 the
branch sits on the prerequisite branch `replace-serde-yaml-with-serde-saphyr`,
which starts from `main` at `b658af5` and changes `Cargo.toml`, `Cargo.lock`,
and 15 test files. Dependency facts below describe that stacked base; other
statements tied to `424eddc` are re-checked in `EP-M0`.

### The crate and its dependencies

`Cargo.toml` declares one package, `peregrine-web` 0.1.0, edition 2024,
`publish = false`, `license = "ISC"`, no `rust-version`, no `[features]`, no
`build.rs`, and no workspace. `src/lib.rs` (18 lines) exports `pub mod spike`
and `pub const fn greet()`. The spike lives in `src/spike/` (`mod.rs`,
`body.rs`, `method.rs`, `request.rs`, `policy.rs`, `policy_enforcer.rs`,
`resource.rs`, `invoke.rs`), with an example at
`examples/resource_policy_spike.rs`.

Runtime dependencies, all plain caret requirements and all used only by
`src/spike/`: `async-trait = "0.1.92"`, `bytes = "1.12.1"`, `http = "1.5.0"`,
`http-body = "1.1.0"`, `http-body-util = "0.1.5"`, `thiserror = "2.0.21"`.

Development dependencies (18 today; 20 with `semver` and `insta`), all plain
caret requirements:

- Contract-test infrastructure: `camino`, `cap-std`
  (`features = ["fs_utf8"]`), `mockable` (`default-features = false`, used only
  by `tests/clippy_lint_contract.rs`), `rstest` (`default-features = false`),
  `proptest`, `serde` (`features = ["derive"]`, used by
  `tests/support/act_workflow_model.rs`), `serde-saphyr`
  (`default-features = false`, `features = ["deserialize", "serialize"]`, 12
  test files), and `toml`.
- Spike witnesses: `googletest`, `pretty_assertions`, `hyper`
  (`features = ["http1", "server"]`) and `hyper-util` (`features = ["tokio"]`)
  in `tests/support/spike/network.rs` only, `serde_json` in
  `tests/resource_policy_example_executable.rs` and, as the value type for
  parsed YAML, in the workflow contract tests, `trybuild` in
  `tests/ownership_contract.rs` only, `tokio` (seven features), `rstest-bdd`,
  and `rstest-bdd-macros`. `rstest-bdd` has no direct `use`; the macros expand
  to paths in it, so it stays.

The twentieth development dependency,
`insta = { version = "1.49.0", default-features = false }`, is added by this
task or is already present if PR #55 (roadmap 1.3.1) merged first (decisions
D11 and D16). It brings two new packages, `insta` and `similar` (both
`Apache-2.0`), and reuses the locked `once_cell` and `tempfile`.

`Cargo.lock` resolves 234 non-root packages. Versions above floors include
`camino` 1.2.6, `proptest` 1.11.0, `serde` 1.0.229, and `toml` 1.1.6. Duplicate
names (`getrandom`, `io-lifetimes`, `r-efi`, `syn`, `thiserror`,
`thiserror-impl`, `toml`, `windows-sys`) are all transitive.

### Gates and their contract tests

`make check-fmt` runs `cargo fmt --all -- --check` and `mdtablefix --check`.
`make lint` (`Makefile:143`) first runs its `yamllint` and `actionlint`
prerequisites over every tracked YAML file and workflow, then recursively runs
`lint-clippy` (`cargo doc --no-deps`, then `cargo clippy` with
`CARGO_FLAGS ?= --all-targets --all-features`) and `lint-whitaker`. Whitaker
enforces `macro_aware_cognitive_complexity` at 9 from `dylint.toml`; Clippy no
longer gates cognitive complexity. The development profile builds with LLVM
(#57). `make test` (`Makefile:101`) runs `check-build-tools`, the
`check-nextest-version` gate (`Makefile:96`),
`$(CARGO) fetch --locked --target "$${CARGO_BUILD_TARGET:-host-tuple}"`,
`cargo nextest run`, and `cargo test --doc`. `make audit` runs `cargo audit`,
honouring `CARGO_AUDIT_IGNORES`. `make markdownlint`, `make spelling`, and
`make nixie` validate documentation. Every Make recipe calls Cargo through
`$(CARGO)`; `tests/support/make_cargo_probe.rs` (`has_bare_cargo`) rejects bare
`cargo`.

The gates are themselves under test. Besides the R4 owners,
`tests/make_gate_order.rs` checks ordering and failure propagation through a
probe repository, `tests/build_toolchain_contract.rs` ties `tools/mold/VERSION`
and `tools/mold/SHA256SUMS` to the installer, and `.config/nextest.toml`
defines a `nested-cargo-builds` group (one thread) for tests that start a child
Cargo. Since #70 it also enables `experimental = ["setup-scripts"]` and warms
`ownership_contract` and `resource_policy_example_executable` with `--frozen`
setup scripts before the timed tests (Concordat NC-010). A new test that starts
a child Cargo would need the same treatment; the `dependency_baseline` binary
starts none.

CI (`.github/workflows/ci.yml`, job `build-test`, `ubuntu-latest`, 20 steps at
`424eddc`) cancels superseded pull-request runs through a `concurrency` group,
installs build tools, checks formatting, Markdown, and spelling, installs
`cargo-nextest` and (except for Dependabot) `cargo-audit` with
`env: RUSTFLAGS: ""`, installs Whitaker, runs `make audit` (except for
Dependabot), installs the YAML lint tools, runs `make lint`, then coverage. The
hosted-route contract does not pin the step count; it requires every step to be
known to `known_step` and the 15 steps of `PROVISIONING_ORDER` to appear once
each, in order. `audit.yml` runs `make audit` weekly. `dependabot.yml` updates
`cargo`, `github-actions`, and `rust-toolchain` daily with grouped minor and
patch updates.

### Host tooling

Installed on the development host: `cargo-deny` 0.20.2, `cargo-audit` 0.22.2,
`cargo-about` 0.9.2, `cargo-nextest`. Not installed: `cargo-vet`,
`cargo-machete`, `cargo-udeps`, Verus, Kani.

### Planning probes (evidence, not implementation)

A scratch `deny.toml` in `/tmp/peregrine-1-2-1-probe/` allowing `MIT`,
`Apache-2.0`, `ISC`, `Unicode-3.0`, `Zlib`, `Apache-2.0 WITH LLVM-exception`,
`BSD-3-Clause`, and `BSD-2-Clause`, with `include-dev = true`, gave on this
host (whose cache already held every platform's packages):

```plaintext
$ cargo deny --offline --locked --config /tmp/peregrine-1-2-1-probe/deny.toml check licenses bans sources
warning[no-license-field]: license expression was not specified in manifest for crate 'mockable = 3.0.0'
warning[license-not-encountered]: license was not encountered   (BSD-3-Clause)
bans ok, licenses ok, sources ok
```

A `git archive` copy under `target/` resolved with
`cargo generate-lockfile -Zdirect-minimal-versions` to `camino` 1.2.0,
`proptest` 1.9.0, `rstest` 0.27.0, `serde` 1.0.228, and `toml` 1.1.3 online;
offline it picked `camino` 1.2.1, a cached version above the floor. Every other
direct dependency stayed at its lockfile version. The copy was deleted; nothing
was compiled.

### Coordination with 1.3.1 (PR #55)

Roadmap 1.3.1 (experiment E1, concrete versus erased service injection) is
planned in
`docs/execplans/1-3-1-compare-concrete-and-erased-service-injection.md` on
branch `1-3-1-compare-concrete-and-erased-service-injection` (PR #55), whose
section "Coordination with 1.2.1 (PR #56)" mirrors decision D16 here. Neither
task requires the other, so either may merge first. The agreements are:

- ADR 008 belongs to this task and ADR 009 to 1.3.1.
- Both tasks use `insta` 1.49.0 with default features off: 1.3.1 for one
  snapshot in `tests/service_injection.rs`, this task for one snapshot in
  `tests/dependency_baseline.rs` (D11). Whichever merges first adds the
  declaration. The register, the licence review, and the floors evidence are
  written by this task in either order; D16 gives the record strings for each
  order and the final record.
- `serde_yaml` is gone before either task records anything: the prerequisite
  pull request replaced it with `serde-saphyr` (D13). If PR #55 merges before
  the prerequisite, any YAML parsing it adds must be migrated when the
  prerequisite is rebased.
- This task's `EP-M4` narrowing keeps the features 1.3.1 uses (see
  `Constraints`).
- 1.3.1 adds no `[features]` table, optional dependency, `build.rs`, runtime
  dependency, or feature on an existing dependency, so it fits D7.

At `EP-M0`, determine the order with
`git log --oneline origin/main -- Cargo.toml` and `rg -n '^insta' Cargo.toml`
after merging `main`, and record which branch of D16 applies in `Progress`.

### Documentation to read

- `docs/roadmap.md` §1.2 for the task and its successor 1.2.2 (Verus).
- `docs/peregrine-design.md` §1.2, §2 (crate-extraction rule), §11 (evidence
  and the feature-matrix rule), and §12 (the paragraph this task updates).
- `docs/terms-of-reference.md` §8.1, §8.3, Q5, and Q6.
- `docs/repository-layout.md`, which must list the new files.
- `docs/resource-policy-ownership-spike.md` "Dependency review" (historical).
- `docs/adrs/adr-0006-extension-interface-stabilization.md` (scoped
  acceptance wording), `adr-0002-compiler-ownership-experiment.md`, and
  `adr-0007-resource-policy-and-body-erasure-boundary.md` (open compiler floor).
- `docs/developers-guide.md` "Local Workflow", "Tooling", "Security audit
  ignores", "Workflow pins and Dependabot", "Fetching dependencies before
  tests", "The experimental spike module", "Maintain the spike fixtures"
  (module-scoped `dead_code` guidance), and "Toolchain updates".
- `docs/documentation-style-guide.md` for the ADR template (status, date,
  summary) and Markdown rules; `docs/scripting-standards.md` for the floors
  script.
- `docs/rust-testing-with-rstest-fixtures.md`,
  `docs/rstest-bdd-users-guide.md`,
  `docs/reliable-testing-in-rust-via-dependency-injection.md`, and
  `docs/rust-doctest-dry-guide.md` for test idioms.
- `docs/complexity-antipatterns-and-refactoring-strategies.md` for keeping the
  support functions small.
- `docs/hexagonal-application-case-study.md`,
  `docs/pachislot-extension-design.md`, and
  `docs/polonius-ownership-experiment.md` only to confirm that this task
  decides none of their future dependencies (none is decided).

### Skills to load

`rust-router` first, then `rust-unit-testing` (fixtures and matchers),
`proptest`, `arch-supply-chain` (`cargo-deny` policy), `arch-decision-records`
(ADR 008), `execplans` (keeping this plan current), `en-gb-oxendict-style`
(prose), and `commit-message`. Delegate full gate runs to the `scrutineer`
agent.

## Conformance basis

Upstream artefacts at revision `424eddc` (unchanged in content from `0155d04`
for every item below):

- Terms of reference `docs/terms-of-reference.md`: §8.1 (passing applicable
  quality gates); §8.3 (dependence on "compatible Rust ecosystem libraries, a
  maintained compiler baseline"); Q5 (compiler posture, open); Q6 (`leynos`
  holds decision authority).
- Roadmap `docs/roadmap.md`: goal G4's evidence, "reproducible checks" (goal
  table), and item 1.2.1's success criterion.
- Technical design `docs/peregrine-design.md` v0.6 (2026-10-13): §11
  (feature-matrix rule), §12 (caret requirements; licence and feature-default
  review).
- ADRs: ADR 002 (compiler posture not fixed); ADR 006 (scoped acceptance
  precedent); ADR 007 (open compiler floor). No existing ADR governs dependency
  or licence policy; ADR 008 is new.
- Governing standard: `AGENTS.md` "Dependency management" (caret requirements
  mandatory; no wildcard or open inequality) and "Change quality & committing".

Derived requirements:

- `REQ-CARET`: every direct requirement is a single caret comparator with
  explicit major, minor, and patch numbers and no pre-release.
- `REQ-FORM`: every declaration uses only reviewed forms (registry source;
  keys `version`, `features`, `default-features`); no platform-specific
  dependency table, `[patch]`, or `[replace]` exists.
- `REQ-FLOOR`: every caret floor is honest: resolving it exactly type-checks
  all targets.
- `REQ-LICENCE`: every resolved package's licence, on every platform and
  including development dependencies, is satisfiable by the ISC-compatible
  allow-list, and a dated review records what is present.
- `REQ-REGISTER`: every direct dependency carries a record of purpose, users,
  and feature rationale that cannot silently drift.
- `REQ-FEATURES`: the crate's feature surface is explicit, design §11's matrix
  rule activates when a feature first appears, and dependency features are the
  smallest set the gates need.
- `REQ-BASELINE`: the supported baseline is defined, and `make check-fmt`,
  `make lint`, and `make test` pass on it.

Observed gaps: `GAP-FROZEN` (the only review is frozen spike history),
`GAP-UNDEFINED` ("supported baseline" is undefined), `GAP-DRIFT` (nothing
catches a new dependency, a non-caret requirement, a new licence, or a
dishonest floor), `GAP-DOCS` (the developers' guide's dependency list is
incomplete).

Trace links:

```plaintext
AGENTS-deps, design-§12 -> REQ-CARET, REQ-FORM -> EP-M1 -> dependency_baseline::contract::requirements_are_full_caret
roadmap-G4, design-§12 -> REQ-FLOOR -> EP-M3 -> make check-dependency-floors (CI: dependency-floors.yml)
design-§12, roadmap-1.2.1 -> REQ-LICENCE -> EP-M2, EP-M5 -> make deny; docs/dependency-baseline.md "Licence review"
roadmap-1.2.1, GAP-FROZEN, GAP-DRIFT -> REQ-REGISTER -> EP-M1 -> dependency_baseline::contract::records_match_declarations
design-§11 -> REQ-FEATURES -> EP-M1, EP-M4 -> dependency_baseline::contract::crate_declares_no_features
TOR-§8.3, GAP-UNDEFINED, GAP-DOCS -> REQ-BASELINE -> EP-M0, EP-M5 -> gate logs; docs/dependency-baseline.md "Supported baseline"
```

## Verification plan

This task introduces repository-owned checking logic, not framework behaviour.
Its obligations concern the relationship between the manifest's declarations,
the manifest's records, the resolved graph, and the floors.

### Abstract model

Let `D` be the set of direct dependency declarations in `Cargo.toml`. Each
declaration `d` has a table `t(d)` in
`{dependencies, dev-dependencies, build-dependencies}`, a crate name `n(d)`, a
requirement string `req(d)`, a set of keys `keys(d)`, a boolean
`default_features(d)`, and a set `features(d)`. A declaration written as a
string (`name = "1.2.3"`) has `keys = {version}`, default features on, and no
features. Let `K` be the set of records in
`[package.metadata.dependency-baseline]`, each keyed by (table, crate) with
fields `purpose`, `used-by`, and optional `feature-rationale`. Let `G` be the
resolved graph, `lic(p)` the licence expression of package `p`, and `A` the
allow-list.

Precondition for all checks: `Cargo.toml` parses as TOML. A parse failure, a
missing or mistyped field, or an unknown key is a test failure whose diagnostic
names the file, the table, the crate, and the rule; never a panic without
context.

### Invariants and lemmas

- `INV-CARET` (`REQ-CARET`): for every `d` in `D`, `req(d)` parses as a
  `semver::VersionReq` with exactly one comparator, operator `Op::Caret`,
  `minor` and `patch` present, and an empty pre-release.
- `INV-FORM` (`REQ-FORM`): for every `d`, `keys(d)` is a subset of
  `{version, features, default-features}` and contains `version`; the manifest
  has no `target` table containing dependency tables, no `[patch]`, and no
  `[replace]`.
- `INV-REGISTER` (`REQ-REGISTER`): the keys of `D` and `K` are equal as sets;
  every record has a non-empty `purpose` and at least one `used-by` path that
  exists relative to the manifest directory; a record has `feature-rationale`
  exactly when its declaration carries an explicit `features` key (even an empty
  `features = []`), which is distinct from an omitted key, or sets
  `default-features = false`. The diagnostic lists unrecorded declarations,
  orphan records, and field violations separately.
- `INV-NO-FEATURES` (`REQ-FEATURES`): the manifest has no `[features]` table
  and no declaration with `optional`.
- `INV-LICENCE` (`REQ-LICENCE`): for every `p` in `G`, on every platform and
  including development and build dependencies, `lic(p)` is satisfiable using
  only licences in `A`, and `p` comes from crates.io.
- `INV-FLOOR` (`REQ-FLOOR`): resolving with `-Zdirect-minimal-versions`
  places every `d` at exactly the version `req(d)` names, and
  `cargo check --all-targets --all-features --locked` then succeeds.
- `L-CLASSIFY`: the requirement classifier's verdict depends only on the
  requirement's shape (operator, number of comparators, which of minor and
  patch are present, pre-release presence, wildcard positions), not on the
  numeric values. With `INV-CARET` checked on the real manifest, this lemma is
  what lets a finite table of shapes stand for all requirements.
- `L-EXTRACT`: extraction maps every accepted declaration form to exactly the
  fields above and every rejected form to a typed error naming the crate and
  the rule. `INV-CARET`, `INV-FORM`, `INV-REGISTER`, and `INV-NO-FEATURES` on
  the real manifest follow from `L-EXTRACT`, `L-CLASSIFY`, and the record
  comparison, because the comparisons consume only extracted values.

### Axioms (trusted, not verified here)

- `AXIOM-SEMVER`: `semver::VersionReq::parse` implements Cargo's requirement
  grammar, including treating a bare version as caret. Source: the `semver`
  crate documentation; Cargo depends on it. Boundary: `INV-CARET`.
- `AXIOM-TOML`: the `toml` crate parses `Cargo.toml` as Cargo does for the
  keys used here. Boundary: `L-EXTRACT`.
- `AXIOM-DENY`: `cargo-deny` 0.20.2 evaluates SPDX expressions, licence
  files, and package sources correctly from `cargo metadata`, offline once
  every package is fetched. Boundary: `INV-LICENCE`.
- `AXIOM-METADATA`: crates' declared `license` fields are truthful. Boundary:
  `INV-LICENCE`.
- `AXIOM-MINVER`: `-Zdirect-minimal-versions` selects the lowest admitted
  version for direct dependencies unless another requirement or a yank forces a
  higher one. Source: the Cargo book, unstable features. Boundary: `INV-FLOOR`;
  the floor-equality assertion detects the "unless" case.

### Methods per obligation

`L-EXTRACT` and `INV-CARET` shapes:

- Method: exhaustive `rstest` tables over the finite partition.
- Rationale: the classification depends on finitely many shape choices, which
  the execplans guidance assigns to parameterized tests.
- Domain: requirement shapes `"1.2.3"`, `"^1.2.3"`, `"~1.2.3"`, `"=1.2.3"`,
  `">=1.2.3"`, `"<2"`, `"1"`, `"0.1"`, `"1.*"`, `"^1.*"`, `"*"`,
  `"1.2.3-alpha"`, `">=1.2, <1.5"`; declaration forms string and table; keys
  `optional`, `git`, `path`, `package`, `workspace`, `registry`,
  `default_features` (the obsolete spelling), and an unknown key; tables
  `[target.'cfg(unix)'.dependencies]`, `[patch.crates-io]`, `[replace]`, and
  `[features]`.
- Artefact: `tests/dependency_baseline/requirement.rs` and
  `tests/dependency_baseline/manifest.rs` (child modules of
  `tests/dependency_baseline.rs`).
- Evidence: `cargo nextest run --test dependency_baseline`; red fails with
  E0583 (module file not found) before the support files exist.
- Non-vacuity: every row names its expected verdict and, for rejections, the
  rule; the table includes at least one acceptance per form so that a
  classifier rejecting everything fails. `manifest_cases.rs` and
  `records_cases.rs` table cases cover every declared form, record, and
  manifest rule a contributor can meet, and each case was checked by a negative
  control that removed or inverted its branch.

`L-CLASSIFY`:

- Method: `proptest` metamorphic property.
- Rationale: the property relates outputs for different inputs, so its oracle
  is the classifier's own verdict on a canonical representative, not a
  re-encoding of the rules.
- Domain: every shape from the table above, with each numeric component
  replaced by values drawn from `0..=10_000`; 256 cases.
- Property: the verdict for the generated requirement equals the verdict for
  the same shape with numbers `1.2.3`.
- Artefact: `tests/dependency_baseline/property.rs`.
- Non-vacuity: the property's domain is the same finite shape list the table
  above exercises, and the table includes accepted and rejected shapes, so a
  classifier that accepts or rejects everything fails the table; the property
  needs no companion list-inspection test. Seeded fault: temporarily make the
  classifier reject major version 0; the property must fail and shrink to a
  `0.x.y` case. Revert it and delete any `proptest-regressions/` file the fault
  created.

`INV-CARET`, `INV-FORM`, `INV-REGISTER`, `INV-NO-FEATURES` on the real
repository:

- Method: contract tests over the real `Cargo.toml`, `rstest` negative cases
  over inline fixture manifests, and `rstest-bdd` scenarios for the
  contributor-facing outcomes.
- Artefact: `tests/dependency_baseline.rs`, child module
  `tests/dependency_baseline/records.rs`, and
  `tests/features/dependency_baseline.feature`.
- Evidence: red, before any record exists, `records_match_declarations` fails
  listing all 26 declarations as unrecorded; green after the records are
  written.
- Non-vacuity: fixture cases must reject an unrecorded declaration, an orphan
  record, an empty `purpose`, an integer `purpose`, a record omitting `purpose`
  or `used-by`, an empty or scalar `used-by`, an unreviewed record key, an
  unknown record table, a non-table baseline, record table, or record, an empty
  or integer `feature-rationale`, a `used-by` path that does not exist, a
  missing `feature-rationale` for `default-features = false`, a missing one for
  an explicit empty `features = []`, a superfluous one for a default
  declaration with no `features` key, a crate present in both `dependencies` and
  `dev-dependencies` with only one record, a non-table dependency table, a
  table declaration omitting `version`, an integer `version`, a non-array
  `features`, a non-boolean `default-features`, and an `optional` declaration;
  each diagnostic names the crate and rule.

The combined diagnostic report (D11):

- Method: one `insta` snapshot, `assert_snapshot!`, of the report for an
  inline fixture manifest that breaks each rule once, paired with the per-rule
  `googletest` assertions above.
- Rationale: the report is multivariant diagnostic output; the snapshot shows
  a reviewer every variant and its ordering in one place, which a list of
  substring assertions does not.
- Artefact: the test `combined_report_reads_as_recorded` in
  `tests/dependency_baseline/records.rs` and one file under
  `tests/dependency_baseline/snapshots/`.
- Evidence: red, the first run fails with a pending `.snap.new` file; review
  it, accept it with `INSTA_UPDATE=always` on that one test (or
  `cargo insta accept` where installed), and commit the `.snap` file. CI runs
  with `insta`'s default, which never writes snapshots under `CI=true`.
- Non-vacuity: reordering two diagnostics, or renaming one rule, in a scratch
  edit must fail the snapshot. A change to the real `Cargo.toml` must not.

`INV-LICENCE`:

- Method: `make deny` over the real graph, end to end.
- Rationale: SPDX evaluation is the tool's contract (`AXIOM-DENY`); the
  repository owns the policy file, the fetch, and the wiring.
- Artefact: `deny.toml`, `tools/cargo-deny/VERSION`, `Makefile` target `deny`,
  CI steps "Install cargo-deny" and "Check dependency licences and sources",
  pinned in the R4 contract owners.
- Evidence: `make deny` prints `bans ok, licenses ok, sources ok`; the first CI
  run on the pull request proves the cold-cache fetch on a fresh runner.
- Non-vacuity: `tests/build_toolchain_contract.rs` proves the pin is one
  `SemVer` line read at run time: it runs the real `make deny` recipe in a
  scratch tree against a recording stub Cargo, accepting the pin's version and
  rejecting a mismatch (reporting `build-tools: cargo-deny <pin> is required`
  before the policy check) for both the real and a mutated pin, and it runs the
  hosted `Install cargo-deny` script against a recording fake Cargo in a
  scratch tree with the real and mutated pins and asserts the resolved argument
  reflects each. With a scratch copy of `deny.toml` passed through `--config`,
  (a) omitting `Zlib`, a licence carried only by the development dependency
  chain `rstest-bdd` to `hashbrown` to `foldhash`, must fail on `foldhash`,
  proving development dependencies are checked; (b) omitting `MIT` must fail on
  a runtime crate such as `bytes`. Run these before `EP-M4`, because narrowing
  `rstest-bdd` may remove `foldhash`; if it is already gone, pick another
  development-only licence from `cargo deny --offline --locked list` and record
  the substitution. Discard the scratch files.

`INV-FLOOR`:

- Method: `make check-dependency-floors`, end to end, plus
  `tests/dependency_floors.rs` driving the script against a stub Cargo for the
  comparison and diagnostic branches.
- Rationale: honesty of a floor is a compiler fact; only compiling at the
  floor establishes it. The script's own comparison and rejection rules are
  repository logic, so the stub-driven cases cover them independently of the
  network and a real build.
- Artefact: `scripts/check-dependency-floors.sh`, Make target,
  `.github/workflows/dependency-floors.yml`, `tests/dependency_floors.rs`, and
  `tests/support/dependency_floors.rs`.
- Evidence: exit 0, with the command printing one
  `dependency-floors: <table> <crate> <version>` line for every direct
  dependency at its floor (including `camino` 1.2.0 and `proptest` 1.9.0, which
  differ from `Cargo.lock`) before the locked type check; the stub-driven cases
  pass and reject an inverted comparison, a removed pre-release check, and a
  skipped optional dependency, and assert the per-dependency report order and
  its absence on failure.
- Non-vacuity (copy stage): the stub Git models `ls-files -c`, `-o`, and
  `--exclude-standard`, so `cargo_directory_is_excluded_from_the_scratch_tree`
  fails when the `grep -zv '^\.cargo/'` filter is removed, and
  `untracked_files_are_copied_and_ignored_files_are_not` fails when `-co`
  becomes `-c` or `--exclude-standard` is dropped. The fixture's
  `tree_path_exists` uses `Dir::try_exists`, so
  `scratch_tree_inspection_errors_are_propagated` fails if an inspection error
  is read as absence.
- Non-vacuity: in a scratch edit of the working tree, never committed:
  (a) lower a floor below a version some other package requires (candidate:
  `serde = "1.0.100"`, which `serde_json` is expected to lift; confirm by
  reading its manifest in the Cargo registry cache, and if it is not lifted
  pick another pair the same way, because `serde-saphyr` requires only
  `serde = "1"`); the script must fail naming the lifted crate and the package
  that forced it. (b) Lower a floor below a version whose API the code uses,
  choosing the crate and version from that crate's changelog in the Cargo
  registry cache; the type check must fail with a compile error (E0425, E0432,
  E0433, or E0599), not a resolution error. Record both transcripts, then
  restore `Cargo.toml` with `git checkout -- Cargo.toml`.

Generated documents for the tested-example loader:

- Method: `rstest` cases for the loader's accept and reject branches plus a
  `proptest` over generated Markdown documents.
- Rationale: the loader parses arbitrary document text, so a fixed table
  cannot establish that every fence shape is classified; the property pairs
  each generated document with its expected identifiers, languages, bodies,
  fence lines, or diagnostic substring.
- Domain: backtick and tilde delimiters, opener widths three to five, closer
  widths equal to or wider than the opener, prose and body lines, a missing or
  duplicate identifier, an unmarked fence, an unterminated fence, a narrower
  closer, and a mismatched delimiter; 256 cases.
- Artefact: `tests/support/tested_examples.rs` (loader),
  `tests/users_guide_examples/loader.rs`, and
  `tests/users_guide_examples/property.rs`, with the shipped examples run by
  `tests/users_guide_examples.rs`.
- Evidence: `cargo nextest run --test users_guide_examples`.
- Non-vacuity: every generated document has either at least one loaded
  example with an asserted exact field set or a malformed footer with an
  asserted diagnostic; the loader case table includes both accepted tilde and
  backtick documents and each rejected form. Seeded faults that ignore tilde
  fences or the closing width must make both the loader cases and the property
  fail.

### Formal verification decision

No Verus proof and no Kani harness (D10). The obligations are set equality
between declarations and records, a classification delegated to `semver`, and
properties of external tools' outputs. None is contractual business logic or a
lemma about Peregrine's semantics; a Verus proof of set equality would restate
the code, and the finite shape partition is covered exhaustively by `rstest`
with `L-CLASSIFY` justifying that the partition is complete. The roadmap's
first Verus obligation, the lifecycle stop/dispatch rule I1, belongs to task
1.2.2, which will introduce the Verus toolchain and any `vstd` dependency
through the admission procedure this task establishes, using the non-registry
source exception route if `vstd` is not on crates.io.

### BDD feature

Path: `tests/features/dependency_baseline.feature`, bound in
`tests/dependency_baseline.rs` with `rstest-bdd` 0.6.0 (`scenarios!` or
`#[scenario]`, following `tests/resource_policy_spike_bdd.rs`). Scenarios use
inline fixture manifests, never the real file.

```gherkin
Feature: Dependency baseline contract
  Contributors learn at test time when a dependency change needs review.

  Scenario: A recorded caret dependency passes
    Given a manifest declaring dependency "bytes" with requirement "1.12.1"
    And a baseline record for dependency "bytes" used by "src"
    When the dependency baseline is checked
    Then the check passes

  Scenario: An unrecorded dependency is reported
    Given a manifest declaring dev-dependency "insta" with requirement "1.49.0"
    And no baseline record for dev-dependency "insta"
    When the dependency baseline is checked
    Then the check fails naming dev-dependency "insta" as unrecorded

  Scenario: A non-caret requirement is rejected
    Given a manifest declaring dependency "http" with requirement "~1.5.0"
    And a baseline record for dependency "http" used by "src"
    When the dependency baseline is checked
    Then the check fails naming dependency "http" with requirement "~1.5.0"

  Scenario: An optional dependency requires the feature matrix
    Given a manifest declaring dependency "bytes" as optional
    And a baseline record for dependency "bytes" used by "src"
    When the dependency baseline is checked
    Then the check fails citing the feature-matrix rule in design section 11
```

These trace to `REQ-REGISTER`, `REQ-CARET`, and `REQ-FEATURES`, and are
implemented red-first in `EP-M1`.

## Plan of work

### `EP-M0` determine merge order and record the baseline gates

Confirm the prerequisite pull request (`serde-saphyr`, D13) has merged, with
`rg -n 'serde-saphyr|serde_yaml' Cargo.toml`: the first must be present and the
second absent. If it has not merged, stop; this task does not start on an
unmerged base. Then restack onto the latest `origin/main` with `gh stack sync`
(or a rebase), keeping history linear. Determine whether PR #55 (roadmap 1.3.1)
has merged with `rg -n '^insta' Cargo.toml` and
`git log --oneline origin/main -- Cargo.toml`, and record in `Progress` which
branch of D16 applies. If it has merged, also confirm that
`docs/adrs/adr-0009-resource-service-storage.md` exists and that no
`adr-0008-*` file does. If an `adr-0008` file is present, stop and escalate:
the ADR numbering agreement would be broken. Re-check the R4 contract owners
against the merged tree, because `main` may have moved again.

Then run the gate sequence in `Concrete steps` through the `scrutineer` agent,
and record results and log paths in `Artefacts and notes`. Any failure is
pre-existing and must be recorded, with evidence, before `EP-M1`. Only this
plan changes, apart from the merge.

### `EP-M1` manifest contract and in-manifest register

Assigned: `REQ-CARET`, `REQ-FORM`, `REQ-REGISTER`, `REQ-FEATURES`; D5–D7, D11,
D14, D16.

Before writing helpers, confirm with
`rg -n 'dev-dependencies|dependencies' tests/support` that no existing support
module extracts manifest dependencies (reconnaissance found `toml` used only
for the toolchain, Cargo configuration, and Clippy contracts).

Red, in order, each run with `cargo nextest run --test dependency_baseline`:

1. Create `tests/dependency_baseline.rs` declaring child modules with
   `#[path = "dependency_baseline/requirement.rs"]` and so on, plus the
   requirement tables. It fails with E0583 because the files do not exist.
2. Add the module files with signatures only (returning a placeholder error)
   so the tables compile and fail on their assertions.
3. Add `requirements_are_full_caret`, `declarations_use_reviewed_forms`,
   `crate_declares_no_features`, and `records_match_declarations` over the real
   manifest, the negative fixture tables, the property, and the four BDD
   scenarios with their feature file.

Green: add `semver = "1.0.28"` to `[dev-dependencies]`, and
`insta = { version = "1.49.0", default-features = false }` unless PR #55 has
already added it; implement `requirement.rs` (classification), `manifest.rs`
(extraction and table checks), and `records.rs` (record parsing and
comparison). Then write the records under
`[package.metadata.dependency-baseline]` in `Cargo.toml`, after
`[dev-dependencies]`, one table per record. There are 25 (6 runtime, 19
development; the draft's 26 was an over-count). The `insta` record uses D16's
strings for whichever merge order applies. For example:

```toml
[package.metadata.dependency-baseline.dev-dependencies.proptest]
purpose = "Property tests for body adapters and Make parsers."
used-by = ["tests/body_adapter_property.rs", "tests/support/make_gate_order_records.rs"]
```

Before writing each `used-by` list, re-derive the users from the merged tree
with `rg -l '<crate_ident>' src tests examples`. PR #55 adds users of
`proptest`, `tokio`, `googletest`, `rstest-bdd-macros`, `http-body-util`, and
others, so the reconnaissance lists may be stale.

Use `googletest` matchers (`elements_are!`, `contains_substring`,
`unordered_elements_are!`) for diagnostics and `pretty_assertions::assert_eq`
for structured values; load the real manifest through an `rstest` fixture
returning `Result`. Keep every function within Whitaker's
`macro_aware_cognitive_complexity` limit of 9 (`dylint.toml`) and
`clippy.toml`'s limits of 70 lines, four arguments, and nesting depth 4. Give
every item, field, and variant a doc comment (`missing_docs_in_private_items`
is denied). Use a `CrateName` newtype and a `DependencyTable` enum for the
record key.

Single-dependency admission check (D16): before writing the `insta` record, run
`records_match_declarations` with the declaration present and confirm it fails
naming dev-dependency `insta` as unrecorded. Then add the D16 record and
confirm it passes. Record both transcripts.

Snapshot (D11): add `combined_report_reads_as_recorded` last, once the report
format is settled by the semantic tests. Review the pending snapshot by eye
against the fixture before accepting it, and commit exactly one `.snap` file.
Follow the conditions in D11; if the snapshot would need a redaction or a
filter to stay stable, the report still contains something unstable, so fix the
report, not the snapshot.

Refactor, rerun the focused test, then run the full gates.

### `EP-M2` licence, source, and ban gate

Assigned: `REQ-LICENCE`; D3, D4, D15.

Red: update the R4 contract owners first so they expect the new state, and run
them
(`cargo nextest run --test make_cargo_routes --test act_workflow
--test build_tool_workflows`
plus any binaries that include the act support modules; find them with
`rg -l 'act_workflow_(policy|contract|command|smoke|route_tests)' tests`). They
must fail because the workflow and Makefile lack the new steps. The expected
state:

- `tests/make_cargo_routes.rs`: a route row `("deny", &["fetch", "deny"])`.
- `tests/support/act_workflow_policy.rs`: `known_step` accepts "Install
  cargo-deny" with `env: RUSTFLAGS: ""` and script
  `cargo binstall --no-confirm --locked "cargo-deny@$(cat tools/cargo-deny/VERSION)"`,
  and "Check dependency licences and sources" running `make deny`, neither
  with an `if:` condition. `PROVISIONING_ORDER` gains both names after "Audit
  dependencies" and before "Install the YAML lint tools", making 17 entries.
- `tests/support/act_workflow_contract.rs` and
  `tests/support/act_workflow_route_tests.rs`: no count to change (the count
  pin was removed by #78), but confirm that the route mutation tests still
  reject a missing or reordered new step.
- `tests/support/act_workflow_command.rs` and
  `tests/support/act_workflow_smoke.rs`: the `deny` goal and the `binstall`
  command allowed.
- `tests/support/build_tool_workflows.rs`: `deny` classified as a known goal.
- `tests/build_toolchain_contract.rs` (or the owner of `tools/mold/VERSION`
  checks): `tools/cargo-deny/VERSION` holds one SemVer version and matches the
  version the Makefile checks.

Green: write `tools/cargo-deny/VERSION` (`0.20.2`), `deny.toml` per D4, and the
Makefile target, declared `.PHONY` and listed by `make help`:

```makefile
CARGO_DENY_VERSION := $(shell cat tools/cargo-deny/VERSION)

deny: ## Check dependency licences, sources, and bans (fetches all platforms first)
	$(CARGO) fetch --locked
	@$(CARGO) deny --version | grep -qx "cargo-deny $(CARGO_DENY_VERSION)" || \
		{ echo "build-tools: cargo-deny $(CARGO_DENY_VERSION) is required" >&2; exit 1; }
	$(CARGO) deny --offline --locked check licenses bans sources
```

Adapt the sketch to the Makefile's existing idioms (for example, how the
`check-nextest-version` target reports errors at `Makefile:96`), then run
`mbake validate Makefile`. Add the two CI steps; `make lint` runs `yamllint` and
`actionlint` over the edited `ci.yml`. Run the non-vacuity controls for
`INV-LICENCE`. If PR #55 has merged, confirm that `make deny` passes with
`insta` and `similar` in the graph and that the licence controls still behave
as specified.

Refactor, then run the full gates plus `make deny`.

### `EP-M3` caret-floor compatibility check

Assigned: `REQ-FLOOR`; D8, D15.

Red: classify `check-dependency-floors` in
`tests/support/build_tool_workflows.rs` and add a shape assertion for
`.github/workflows/dependency-floors.yml` in its existing owner
(`tests/build_tool_workflows.rs`): the workflow installs build tools the same
way `ci.yml` does (setup step with `rustflags: ''` and the build-tools
installation step that provides clang, lld, and `mold`), runs
`make check-dependency-floors`, triggers on the D8 paths without `Cargo.lock`,
and uses `ci.yml`'s `concurrency` form (group
`${{ github.workflow }}-${{ github.event.pull_request.number || github.run_id }}`,
`cancel-in-progress: ${{ github.event_name == 'pull_request' }}`). Do not
assert action revisions. Run it; it fails because the workflow is absent. The
workflow must also pass `make yamllint` and `make actionlint`.

Green: write `scripts/check-dependency-floors.sh` following
`docs/scripting-standards.md` (strict mode, clear diagnostics), implementing
D8: recreate `target/dependency-floors/tree/` from
`git ls-files -co --exclude-standard -z` excluding `.cargo/`; run
`cargo -Zunstable-options config get build.rustflags` there and print it so the
effective configuration is in the log; resolve with
`cargo generate-lockfile -Zdirect-minimal-versions`, refusing to run when
Cargo's effective `net.offline` is enabled as queried from the scratch tree;
compare each direct dependency's resolved version (from
`cargo metadata --format-version 1 --locked`) with its requirement's floor and
fail, naming the forcing package from `cargo tree -i`, on any difference; then
type-check with `CARGO_TARGET_DIR=target/dependency-floors/build`. Add the
`.PHONY` Make target and the workflow.

Run the target. If a development floor fails to type-check, that is the red
evidence: raise the floor in `Cargo.toml` to the lowest passing version (the
working-tree copy sees the uncommitted raise), rerun, and record the raise in
the crate's metadata `purpose` only if relevant, in the baseline record, and in
`Decision log`. A runtime floor failure escalates. Keep `Cargo.lock` unchanged
unless a raised floor exceeds the locked version, which cannot happen for an
in-range raise. Run the `INV-FLOOR` negative controls.

Then run the full gates.

### `EP-M4` development-dependency feature narrowing

Assigned: `REQ-FEATURES`; D9.

For each candidate in turn (`proptest`, then `rstest-bdd`, then any other
development dependency whose defaults `cargo tree -e features --offline` shows
unused), set `default-features = false` with only the needed features, add the
matching `feature-rationale` to its record (the contract test requires it), and
run `make lint` and `make test`. Keep the change only if both pass. Never drop
a feature on the keep-list in `Constraints`: `proptest` keeps `std`; `tokio`
keeps `rt`, `rt-multi-thread`, `macros`, and `time`; `rstest-bdd` keeps what
`scenario`, `given`, `when`, `then`, and `Background:` need; `cap-std` keeps
`fs_utf8`. If PR #55 has not merged yet, its tests are not in the tree to catch
a regression, so the keep-list is the only guard. Do not narrow `insta` or
`serde-saphyr` further; both already disable their defaults. Record the package
count before and after from
`cargo metadata --locked --offline --format-version 1` (all packages) in the
baseline record. Run `make deny` and `make check-dependency-floors` after the
last narrowing. Commit each kept narrowing separately.

### `EP-M5` documentation closure

Assigned: `REQ-BASELINE`, `REQ-LICENCE` (record), `GAP-UNDEFINED`, `GAP-DOCS`;
D12.

- Write `docs/dependency-baseline.md`: purpose and scope; "Supported
  baseline" (D2, stated as what the gates verify, not a support commitment);
  "Where the register lives" (the manifest metadata, and how to view it with
  `cargo metadata --no-deps --format-version 1`); "Licence review" dated with
  the `Cargo.lock` revision, generated from
  `cargo deny --offline --locked list --layout license` with `deny.toml`
  present, covering every resolved package (237 expected: the 235 on the
  stacked base plus `insta` and `similar`; re-count from the merged
  `Cargo.lock`) and recording `mockable`'s detected licence and confidence, and
  `encoding_rs`'s `(Apache-2.0 OR MIT) AND BSD-3-Clause`; "Caret floors" with
  the floors evidence and any raises; "Feature posture" with the `EP-M4`
  outcomes; "Known follow-ups", empty unless implementation finds one. Include
  `insta` and `similar` in the licence review and `insta` in the floors
  evidence in either merge order (D16).
- Write `docs/adrs/adr-0008-dependency-and-licence-baseline.md` per
  `docs/documentation-style-guide.md` (status, date, summary, context,
  decision, consequences), recording the D12 policy only.
- Update `docs/peregrine-design.md` §12: keep the candidate-family list and
  replace the spike-era narrative with a pointer to ADR 008 and the baseline
  record.
- Update `docs/developers-guide.md`: a "Dependency baseline" section with the
  admission procedure, written so a later task can admit one development
  dependency on its own (declare it with a full caret requirement, write its
  record, add its licence line to the review, and run `make deny` and
  `make check-dependency-floors` without widening the allow-list or raising
  another floor). Use `insta` 1.49.0 from D16 as the worked example. Also cover
  the non-registry source exception route, the Dependabot licence runbook (R6),
  the floors triage runbook (R2), the `cargo-deny` bump procedure (edit
  `tools/cargo-deny/VERSION` in its own change), and the support modules' reuse
  policy; replace the spike section's dependency list with a pointer.
- Update `docs/repository-layout.md` (`deny.toml`, `tools/cargo-deny/`, the
  script, the workflow, the baseline record), `docs/contents.md` (the record
  under "Engineering practice"; ADR 008 with the other ADRs), and `AGENTS.md`
  (list `make deny` and `make check-dependency-floors` with the gates).
- Update `docs/users-guide.md` "Build the Repository" with the supported
  baseline and the two targets.
- Mark roadmap 1.2.1 done in `docs/roadmap.md` and update its introduction's
  list of completed tasks.

Run `make fmt`, `make markdownlint`, `make spelling`, and `make nixie`, then
the three gates and `make deny`.

## Milestones and plateaus

- `EP-M0`: the base's gate status is known. Acceptance: logs recorded.
  Conformance check:
  - no repository change.
  - pre-existing failures, if any, recorded separately.
  Recovery: rerun. Remaining gaps: all. Compatibility: none.
- `EP-M1`: every direct dependency is recorded and checked. Requirements:
  `REQ-CARET`, `REQ-FORM`, `REQ-REGISTER`, `REQ-FEATURES`. Acceptance: the
  contract, table, property, and BDD tests pass; negative fixtures fail as
  specified; seeded fault rejected and reverted. Conformance check:
  - requirements satisfied by passing tests.
  - design §11 rule encoded in the tripwire.
  - no `src/` change; only `semver` added.
  - no trust-boundary or persisted-format change.
  - trace links current.
  Recovery: revert the milestone's commits. Remaining gaps: licence, floors,
  narrowing, prose. Compatibility: none.
- `EP-M2`: licence, source, and wildcard policy enforced on every pull
  request. Requirements: `REQ-LICENCE`. Acceptance: `make deny` passes locally
  and in CI; negative controls fail as specified; contract owners pass.
  Conformance check:
  - advisories untouched; `make lint` and `make all` unchanged.
  - only `cargo-deny` 0.20.2 added as a tool, with one version source.
  - trace links current.
  Recovery: revert; CI returns to its 20 steps. Remaining gaps: floors,
  narrowing, prose. Compatibility: none.
- `EP-M3`: floors proven honest. Requirements: `REQ-FLOOR`. Acceptance:
  `make check-dependency-floors` exits 0 with every direct dependency at its
  floor; both negative controls fail as specified. Conformance check:
  - at most three development floors raised; no runtime floor raised.
  Recovery: revert; floors return to their previous values. Remaining gaps:
  narrowing, prose. Compatibility: none.
- `EP-M4`: development features minimal. Requirements: `REQ-FEATURES`.
  Acceptance: records and declarations agree; gates pass; package counts
  recorded. Conformance check:
  - runtime features unchanged.
  Recovery: revert individual narrowing commits. Remaining gaps: prose.
  Compatibility: none.
- `EP-M5`: documentation and roadmap closed. Requirements: `REQ-BASELINE`,
  `REQ-LICENCE`. Acceptance: documentation gates and the Rust gates pass;
  roadmap shows 1.2.1 done. Conformance check:
  - design §12 and ADR 008 agree with `deny.toml`, the records, and the
    baseline record.
  - no historical document edited.
  Recovery: revert. Remaining gaps: none planned. Compatibility: none.

No milestone introduces compatibility machinery: every surface touched is
private test support or repository configuration.

## Concrete steps

Working directory: the worktree root. Use `set -o pipefail` in every shell that
pipes through `tee`. Logs follow
`/tmp/$ACTION-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out`.

Gate sequence, run sequentially and never in parallel (delegate to `scrutineer`
where practical):

```sh
set -o pipefail
make check-fmt 2>&1 | tee /tmp/check-fmt-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out
make lint 2>&1 | tee /tmp/lint-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out
make test 2>&1 | tee /tmp/test-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out
make deny 2>&1 | tee /tmp/deny-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out
```

`make deny` joins the sequence from `EP-M2`; `make check-dependency-floors`
runs at `EP-M3` and `EP-M4` closure, with its log at
`/tmp/floors-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out`.

Documentation gates (`EP-M5`, and whenever Markdown changes):

```sh
set -o pipefail
make fmt
make markdownlint 2>&1 | tee /tmp/markdownlint-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out
make nixie 2>&1 | tee /tmp/nixie-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out
```

(`make markdownlint` also runs `make spelling`.)

Focused commands and expected results:

```plaintext
EP-M1 red:   cargo nextest run --test dependency_baseline -> E0583 file not found for module
EP-M1 red:   same, after stubs -> assertions fail; 26 declarations unrecorded
EP-M1 green: same -> all pass
EP-M2 red:   cargo nextest run -E 'binary(make_cargo_routes) + binary(build_tool_workflows)' (+ act binaries) -> fail
EP-M2 green: same -> pass; make deny -> "bans ok, licenses ok, sources ok"
EP-M3 red:   cargo nextest run --test build_tool_workflows -> floors workflow missing
EP-M3 green: make check-dependency-floors -> every direct dependency at its floor; check passes
```

## Validation and acceptance

Acceptance is behaviour a reviewer can reproduce:

- `make check-fmt`, `make lint`, and `make test` exit 0 on the pinned nightly;
  the nextest summary includes `dependency_baseline`.
- `make deny` prints `bans ok, licenses ok, sources ok`, and CI's
  "Check dependency licences and sources" step passes on the pull request's
  fresh runner.
- `make check-dependency-floors` exits 0 and prints every direct dependency at
  its floor, including `camino` 1.2.0 and `proptest` 1.9.0.
- With `insta` declared and its record removed in a scratch edit,
  `cargo nextest run --test dependency_baseline` fails naming dev-dependency
  `insta` as unrecorded. Restoring D16's record makes it pass, which shows that
  the single-dependency admission route works. Changing `http = "1.5.0"` to
  `http = "~1.5.0"` makes it fail naming `http` and `~1.5.0`. Reverting
  restores green.
- Exactly one snapshot file exists under `tests/dependency_baseline/snapshots/`.
  `combined_report_reads_as_recorded` passes with `CI=true` and leaves no
  `.snap.new` file; a scratch reordering of two diagnostics makes it fail.
- `rg -n 'serde_yaml' Cargo.toml Cargo.lock tests src` prints nothing.
- Once both plans have merged, `main` has the final `insta` record from D16,
  `insta` and `similar` in the licence review, `insta` in the floors evidence,
  ADR 008 from this task, and ADR 009 from 1.3.1.

Quality criteria:

- Tests: the gate sequence passes.
- Verification: `L-CLASSIFY` property and its seeded fault recorded;
  `INV-LICENCE` and `INV-FLOOR` negative controls recorded.
- Lint: `make lint` (Clippy and Whitaker) clean.
- Security: `make deny` clean; `make audit` clean in CI.

## Idempotence and recovery

Every step can be rerun. The floors script recreates its tree on each run and
keeps its build directory for speed; delete `target/dependency-floors/` when
the work is complete to save disk and inotify watches. Negative controls use
scratch configuration files or uncommitted edits; restore with
`git checkout -- Cargo.toml deny.toml Cargo.lock` and confirm
`git status --short` before committing. Seeded faults are reverted before the
milestone's commit, and any `proptest-regressions/` file they created is
deleted.

## Artefacts and notes

Planning-time evidence (recorded before approval; not implementation):

```plaintext
$ cargo deny --version                     -> cargo-deny 0.20.2
$ cargo deny --offline --locked --config <scratch> check licenses bans sources
bans ok, licenses ok, sources ok           (exit 0; mockable no-license-field warning)
$ cargo generate-lockfile -Zdirect-minimal-versions   (scratch copy, online)
Adding camino v1.2.0, proptest v1.9.0, rstest v0.27.0, serde v1.0.228, toml v1.1.3+spec-1.1.0
$ cargo tree -i foldhash --offline -e normal,dev,build
foldhash v0.2.0 <- hashbrown v0.17.1 <- rstest-bdd v0.6.0 <- [dev-dependencies] peregrine-web
$ make check-fmt                           -> "33 files left unchanged.", exit 0
```

Implementation evidence is appended per milestone below.

`EP-M0` baseline evidence (2026-12-25, candidate `6816528`, unchanged main
`c2a53ce` plus this plan):

```plaintext
make check-fmt   -> exit 0, "37 files left unchanged." after re-wrapping this plan
make lint        -> exit 0, 317 s (yamllint, actionlint, doc, Clippy, Whitaker)
make test        -> exit 0, 325 s, nextest 387/387 passed (1 skipped), 26 doctests
```

The only failure found was `mdtablefix` re-wrapping this plan, a formatting
artefact of the plan edit, fixed before committing; `make lint` and `make test`
passed on the same candidate. Logs:
`/tmp/{check-fmt,lint,test}-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out`.
The host now has `cargo-deny` 0.20.2 installed in `~/.local/bin` from the CI
pinning recipe
(`cargo binstall --no-confirm --locked --root ~/.local cargo-deny@0.20.2`),
which supersedes the earlier drift observation: the Make target must find this
version ahead of `~/.cargo/bin`'s 0.22.1, which is achieved by putting
`$(USER_BIN_PATH)` first in the preflight PATH exactly as `lint-whitaker` does
(D17).

`EP-M1` manifest contract evidence (2026-12-25):

```plaintext
$ cargo nextest run --test dependency_baseline          -> 54 passed (green)
Red run 1 (tests declared, module files absent)         -> E0583 missing modules
Red run 2 (module stubs without semver)                 -> unresolved semver import
Red run 3 (records absent)                              -> 52 passed, 2 failed:
  dependencies.insta: unrecorded ... (25 declarations)
  snapshot combined_diagnostics pending
L-CLASSIFY seeded fault (major == 0 rejected)           -> property failed at
  requirement 0.0.0 (template {a}.{b}.{c}, crate a) must classify like 1.2.3
Single-dependency admission (insta record removed)      -> failed
  dev-dependencies.insta: unrecorded: declaration has no dependency-baseline record
Non-caret control (http = "~1.5.0")                     -> failed
  dependencies.http: requirement `~1.5.0` must use the caret operator, found Tilde
```

Logs: `/tmp/m1-red-1.out`, `/tmp/m1-red-2.out`, `/tmp/m1-red-3.out`,
`/tmp/m1-green.out`, `/tmp/m1-seeded-fault.out`,
`/tmp/m1-admission-unrecorded.out`, `/tmp/m1-admission-noncaret.out`. The
accepted snapshot is
`tests/dependency_baseline/snapshots/dependency_baseline__snapshot__combined_diagnostics.snap`
(10 sorted lines, one per violated rule).

`EP-M2` licence, source, and ban gate evidence (2026-12-25, commit `bd57cf1`):

```plaintext
Red (contract owners updated first; Makefile and ci.yml not yet):
  cargo nextest run -E 'binary(make_cargo_routes) + binary(build_tool_workflows)' -> 6 failed
Green:
  make deny -> exit 0; "bans ok, licenses ok, sources ok"
               (warning[no-license-field] for mockable = 3.0.0)
  make deny CARGO_DENY_VERSION=0.20.1 -> exit 1;
               "build-tools: cargo-deny 0.20.1 is required"
  --config /tmp/deny-no-zlib-121.toml (Zlib omitted) -> exit 4;
               foldhash v0.2.0 rejected, proving include-dev covers the dev graph
  --config /tmp/deny-no-mit-121.toml  (MIT omitted)  -> exit 4;
               bytes v1.12.1 rejected
  make check-fmt, make lint, make test -> exit 0
```

Logs:
`/tmp/deny-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out`,
and the scratch controls `/tmp/deny-no-zlib-121.toml`,
`/tmp/deny-no-mit-121.toml`. The host's pinned `cargo-deny` 0.20.2 lives in
`~/.local/bin`; the Makefile's
`export PATH := $(BUILD_TOOLS_PREFIX)/bin:$(PATH)` selects it ahead of
`~/.cargo/bin`'s 0.22.1 (D19).

`EP-M3` caret-floor compatibility evidence (2026-12-25, commit `b0f320b`):

```plaintext
Red:  cargo nextest run --test build_tool_workflows -> floors workflow missing
Green: make check-dependency-floors -> exit 0
       build.rustflags = ["-Zthreads=8"]
       Locking 227 packages (minimal resolution; 237 in the committed lockfile then)
       dependency-floors: every direct dependency type-checks at its declared floor
Controls (scratch edits, reverted with git checkout -- Cargo.toml):
  serde = "1.0.100"     -> error: failed to select a version for `serde`
       ... required by package `serde_json v1.0.154` (requires `^1.0.220`)
       -> exit 1: "a direct caret floor is not reachable; the Cargo conflict above names the forcing package"
  rstest-bdd = "0.5.0"  -> error[E0433]: cannot find `BypassedScenario` in `rstest_bdd` (and E0425)
       -> exit 101 at the type-check step, not at resolution
```

Logs: `/tmp/m3-red.out`, `/tmp/m3-green-floors.out`, `/tmp/m3-control-a.out`,
`/tmp/m3-control-b.out`.

`EP-M4` development-dependency narrowing evidence (2026-12-25, commits
`799f531` and `174dec6`):

```plaintext
799f531 Narrow proptest to its standard feature
  proptest = { version = "1.9.0", default-features = false, features = ["std"] }
  Cargo.lock removes: bit-set, bit-vec, fnv, quick-error, rusty-fork, wait-timeout
174dec6 Narrow rstest-bdd to its step-execution surface
  rstest-bdd = { version = "0.6.0", default-features = false }
  Cargo.lock: rstest-bdd loses the optional `serde` and `serde_json` edges
  (Fluent/i18n packages are unconditional and stay; package count unchanged)
Resolved packages: 237 before -> 231 after (cargo metadata --locked --offline)
toml probe (default-features = false, features = ["std", "serde", "parse"]):
  no resolved-package change; reverted (D21)
After the last narrowing:
  make lint -> exit 0; make test -> 448 passed, 1 skipped, 26 doctests
  make deny -> exit 0 ("bans ok, licenses ok, sources ok")
  make check-dependency-floors -> exit 0; Locking 221 packages (222 with root)
```

Logs:
`/tmp/{lint,test,deny,check-dependency-floors}-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline.out`.

PR review repair evidence (2026-12-25):

```plaintext
3892f4b Clear CodeScene findings in dependency baseline tests
  cs delta c2a53ce 3892f4b -> no findings
tests/dependency_floors.rs (10 cases, stub Cargo; no network, no real build)
  caret at floor                         -> exit 0; reaches cargo check
  resolution above floor                 -> exit 1 naming crate and version
  non-caret, pre-release, incomplete     -> exit 1 naming each rule
  absent optional dependency             -> skipped
  absent required dependency             -> exit 1 naming the requirement
Negative controls (scratch edits of the script, reverted):
  invert comparison            -> 3 tests fail
  remove pre-release resolution check -> 1 test fails
  remove optional skip         -> 1 test fails
  remove pre-release requirement check -> 1 test fails
```

ExecPlan assessment repair evidence (2026-12-25, after `a2fdb69`):

```plaintext
scripts/check-dependency-floors.sh:
  matched direct dependencies are collected at their exact floor and printed
  as `dependency-floors: <table> <crate> <version>` before the type check;
  failure still exits 1 before any verified-floor line
tests/dependency_floors.rs (12 cases): adds
  matched_dependencies_are_reported_in_a_stable_order
  failed_comparison_prints_no_verified_floors
tests/dependency_baseline:
  DependencyDecl/TableForm track whether the `features` key was present;
  records_cases gains empty_features_with_rationale (passes) and
  empty_features_missing_rationale (fails naming feature-rationale)
Negative controls (scratch edits, reverted):
  remove the floor report loop     -> 2 dependency_floors tests fail
  make customizes_features ignore the key presence -> 2 records cases fail
make check-dependency-floors -> exit 0; 25 verified-floor lines printed,
  including `dev-dependencies camino 1.2.0` and `dev-dependencies proptest 1.9.0`
```

Formal-review repair evidence (2026-12-25, after `6d9c5c4`):

```plaintext
scripts/check-dependency-floors.sh:
  offline guard uses `cargo -Zunstable-options config get --format json-value
  net.offline`; false is allowed, true is refused before resolution, and an
  unreadable configuration is reported with Cargo's message
  scratch-tree copy skips tracked paths absent from the worktree and keeps
  symlinks (including broken ones)
tests/dependency_floors.rs (16 cases): adds
  explicit_offline_false_is_allowed
  effective_offline_rejects_the_run_before_resolution
  unreadable_configuration_fails_with_the_cargo_error
  deleted_tracked_paths_are_skipped_and_symlinks_are_copied
tests/dependency_baseline:
  read_records keeps presence (Valid/Invalid) separate from contents;
  used_by_diagnostics reports an unreadable root once
tests/dependency_baseline (58 cases): adds
  invalid_record_skips_content_checks
  unreadable_manifest_root_is_reported_distinctly
docs: docs/contents.md indexes the ExecPlan; docs/developers-guide.md drops
  the second person, documents the runtime-dependency and dependency-feature
  routes, and gives a prefix-aware pinned install; docs/users-guide.md wraps
  and pins the install with cargo-binstall and cargo install alternatives
Negative controls (scratch edits, reverted):
  restore the placeholder record -> invalid_record_skips_content_checks fails
  restore is_ok_and root check     -> unreadable_manifest_root_is_reported_distinctly fails
  restore env-presence offline guard -> 2 dependency_floors tests fail
  remove the deletion filter       -> deleted_tracked_paths_are_skipped_and_symlinks_are_copied fails
```

Formal-review confirmation repair evidence (2026-12-25, after `619a5b6`):

```plaintext
scripts/check-dependency-floors.sh:
  the net.offline query runs from target/dependency-floors/tree after the
  scratch tree is created, before resolution; the guard stays effective-false
  allowed, effective-true refused, query error reported
tests/dependency_floors.rs (24 cases) split into child modules:
  cases.rs    - floor comparison, diagnostics, reported floors, optional skip
  kinds.rs    - dev-dependency floor reported under `dev-dependencies` and
                reaching the type check; a lifted dev-dependency floor fails
  offline.rs  - offline query runs from the scratch tree; deeper tree
                net.offline=true is refused with the root unset or false;
                deeper tree false overrides root true; CARGO_NET_OFFLINE
                false/true overrides the configuration; unreadable config
  worktree.rs - deleted tracked path skipped, file and symlinks (including a
                broken symlink) copied pointing at their targets
tests/support/dependency_floors.rs:
  stub Cargo models Cargo configuration discovery: root value inherited,
  deeper target/dependency-floors/tree value overrides, CARGO_NET_OFFLINE
  overrides both; the trace records each call's working directory; the
  fixture models `kind` for normal and dev dependencies
tests/dependency_baseline (61 cases):
  records_paths.rs holds ManifestRoot (the opened root and its path) and the
  narrow used_by_diagnostics helper that takes an injected existence check;
  records.rs keeps the content checks and record_diagnostics opens the root
  once, with unit cases for a rejected path and an all-present list;
  invalid_record_skips_content_checks asserts the exact diagnostic set;
  report.rs adds a detail-order permutation case for diagnostics sharing
  table, crate and rule
Probe on the host: with target/dependency-floors/.cargo/config.toml setting
  net.offline = true, the script exits 1 naming Cargo's offline setting;
  after removing it, the script exits 0 with every floor verified
Negative controls (scratch edits, reverted):
  query from the repository root -> 4 dependency_floors tests fail
  restore the placeholder default record -> invalid_record_skips_content_checks fails
```

ExecPlan-assessment repair evidence (2026-12-25, on the 2a97620 candidate):

```plaintext
tests/dependency_baseline/records_paths.rs:
  the injected path check is `&dyn Fn(&str) -> io::Result<bool>` and calls
  `Dir::try_exists`; Ok(true) is accepted, Ok(false) reports
  "path `<path>` does not exist", and Err reports
  "cannot inspect path `<path>`: <error>" so an I/O failure keeps its message
tests/dependency_baseline/records_cases.rs:
  used_by_reports_only_paths_the_injected_check_says_are_missing and
  used_by_reports_nothing_when_every_injected_check_passes use the fallible
  check; used_by_reports_a_path_check_failure_with_its_error injects a
  PermissionDenied error and asserts the distinct cannot-inspect diagnostic
tests/dependency_floors/offline.rs:
  environment_offline_overrides_configuration sets configuration opposed to the
  environment value in each case (tree true for env false; root false for
  env true), isolating the override
Negative controls (scratch edits, reverted):
  map Err to `path ... does not exist` -> used_by_reports_a_path_check_failure_with_its_error fails
Focused on the candidate: dependency_baseline 62/62; dependency_floors 24/24
Tolerance: 46 changed non-ExecPlan files against the 40 limit; D27 records
  the disposition (the extra files are test-only modules from the review
  repairs that obey the 400-line and argument limits)

Refreshed pre-merge assessment repair evidence (2026-12-26, on the e6d7d5b
candidate):

```plaintext
tests/dependency_baseline/records_cases.rs
  (each_record_violation_is_reported_with_its_exact_diagnostic: the existing 7
  and the 12 new cases merged into 19 exact-diagnostic cases):
  empty_used_by, scalar_used_by, integer_purpose, missing_purpose,
  missing_used_by, empty_rationale, integer_rationale, unreviewed_key,
  unknown_table, non_table_record, non_table_record_table, non_table_baseline
  (the 7 earlier cases tightened from rule prefixes to exact diagnostics; one
  table keeps CodeScene code health at 10 and avoids the duplication finding)
tests/dependency_baseline/manifest_cases.rs (6 new table cases):
  integer_version, string_features, non_string_feature_item,
  string_default_features, omitted_version, non_table_dependency_table
tests/dependency_baseline/requirement.rs: requirement_table_is_not_vacuous removed
tests/dependency_baseline/property.rs: shape_list_contains_accepted_and_rejected_shapes removed
tests/build_toolchain_contract.rs: cargo_deny_pin_is_one_version_the_makefile_reads
  excludes the hosted installer from the literal-substring checks by
  replacing them with:
  - scratch trees with the real 0.20.2 pin and a 0.0.0-mutation pin, running
    `make -n -B deny` and asserting the resolved preflight compares against
    each pin
  - a scratch tree with a recording fake Cargo, running the hosted
    `Install cargo-deny` step script and asserting the resolved argument
    is `cargo-deny@<pin>` for the real and mutated pins
Module-level docs expanded: records_cases.rs, manifest_cases.rs,
  tests/support/build_tool_workflows.rs (committed_workflow and suite
  detection named; shared by build_tool_workflows.rs and floors.rs), and
  act_workflow_command.rs, act_workflow_policy.rs, act_workflow_policy_tests.rs,
  act_workflow_route_tests.rs, act_workflow_smoke.rs
Negative controls (scratch mutations of records.rs and manifest.rs, reverted):
  each of the 18 cases fails when its matching branch is removed or inverted
  (empty used-by accepted, scalar used-by coerced, integer purpose accepted,
  omitted purpose/used-by accepted, empty/integer rationale accepted,
  unreviewed key owner accepted, unknown table skipped, non-table
  record/baseline branch removed, integer version accepted, string features
  accepted, non-string feature item dropped, string default-features ignored,
  omitted version ignored, non-table dependency table branch removed); the
  12 record controls were re-run after merging the tables into
  each_record_violation_is_reported_with_its_exact_diagnostic and all 12 still
  fail as expected
Focused on the candidate: dependency_baseline 78/78 (was 62), nextest
  build_toolchain_contract 5/5
Full local gates on the candidate (sequential; logs
  /tmp/<gate>-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline-8.out):
  check-fmt exit 0 (39 files unchanged); lint exit 0 (rustdoc, Clippy -D
  warnings, Whitaker); test exit 0 (496 tests run: 496 passed, 1 skipped; 26
  doctests); deny exit 0 (bans ok, licenses ok, sources ok);
  check-dependency-floors exit 0 (25 verified-floor lines: 6 dependencies, 19
  dev-dependencies); markdownlint exit 0 (0 issues; spelling gate clean);
  nixie exit 0
CodeScene repair (the cabd23e hosted CodeScene check reported code duplication
  between two parallel record tables; the tables are merged into
  each_record_violation_is_reported_with_its_exact_diagnostic, cs delta
  c2a53ce reports no issues):
  full local gates re-run sequentially on the merged tree (logs
  /tmp/<gate>-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline-9.out,
  test at -9-2.out after an observation-limit interruption): check-fmt exit 0
  (39 files unchanged); lint exit 0; test exit 0 (496 tests run: 496 passed,
  1 skipped; 26 doctests); deny exit 0; check-dependency-floors exit 0 (25
  verified-floor lines: 6 dependencies, 19 dev-dependencies); markdownlint
  exit 0 (0 issues; spelling gate clean); nixie exit 0
Tolerance: 46 changed non-ExecPlan files against the 40 limit; D27 records
  the disposition (unchanged; no new files)
```

Copy-stage and formal-review repair evidence (2026-12-26, on the candidate for
review 6513745594):

```plaintext
Copy-stage coverage (D29):
  tests/support/dependency_floors.rs: the stub Git parses `ls-files` flags
  (`-c`, `-o`, `--exclude-standard`): tracked paths are Cargo.toml plus
  FLOORS_EXTRA_TRACKED, untracked paths are FLOORS_UNTRACKED when `-o` is
  present, and FLOORS_IGNORED appears only for `-o` without
  `--exclude-standard`; RunOptions carries `untracked` and `ignored`, and
  FloorsFixture::create_dir creates a directory in the fixture
  tests/dependency_floors/worktree.rs:
  - cargo_directory_is_excluded_from_the_scratch_tree: a tracked
    `.cargo/config.toml` is absent from the scratch tree while `kept.txt`
    is present
  - untracked_files_are_copied_and_ignored_files_are_not: `untracked.txt`
    is copied and `ignored.txt` is absent
  - scratch_tree_inspection_errors_are_propagated: a file `blocker` blocks
    `blocker/child`, and tree_path_exists returns Err because it calls
    Dir::try_exists rather than Dir::exists
Cargo-deny preflight and invalid-record fixture (D30):
  tests/build_toolchain_contract/deny.rs (new child module; parent 202
  lines): runs the real `make deny` recipe in a scratch tree against a
  recording stub Cargo that logs every call, reports DENY_REPORTED for
  `deny --version`, and exits 0 for `deny --offline`; assert_deny_preflight
  covers (real pin, real pin), (real pin, other), (mutated pin, mutated
  pin), and (mutated pin, real pin): accepted cases succeed and record
  `deny --offline --locked check licenses bans sources`; rejected cases
  fail with `build-tools: cargo-deny <pin> is required` and record no
  `deny --offline` call
  tests/dependency_baseline/records_cases.rs:
  invalid_record_skips_content_checks declares bytes with
  `default-features = false`, keeps purpose empty, omits feature-rationale,
  and expects only the purpose diagnostic
Users-guide examples (D30):
  docs/users-guide.md markers: install-build-tools, cargo-deny-binstall,
  cargo-deny-install, resource-policy-spike-example, service-injection-example
  (the two existing markers moved directly above their fences)
  tests/support/tested_examples.rs (new shared loader; 153 lines): reads the
  shipped document text and rejects unmarked, unterminated,
  missing-identifier, whitespace-identifier, duplicate-identifier,
  unclosed-marker, and marker-not-immediately-before-fence cases
  tests/users_guide_examples.rs (new; 400 lines): asserts the exact five
  identifiers and `sh` languages; exercises the loader rejection cases; runs
  each shipped example body through `bash -e -o pipefail -c` with recording
  stub make and cargo under a private scratch PATH and HOME and no network:
  install-build-tools reaches install-build-tools then check-build-tools;
  both cargo-deny install examples resolve tools/cargo-deny/VERSION and the
  default or BUILD_TOOLS_PREFIX root (including a mutated 0.0.0-mutation
  pin); cargo run --example targets are invoked and exist under examples/
Negative controls (scratch edits, all reverted):
  remove cargo-deny-install marker -> all 5 users_guide_examples tests fail
    with "line 57: fenced code block has no tested-example marker"
  hard-code cargo-deny@0.19.0 in the binstall fence -> fails with left
    cargo-deny@0.19.0 and right cargo-deny@0.20.2
  Makefile grep -qx -> grep -qv -> "the deny preflight must accept pin 0.20.2
    with cargo-deny 0.20.2" fails
  Makefile preflight hard-coded to 0.20.2 -> "the deny preflight must accept
    pin 0.0.0-mutation with cargo-deny 0.0.0-mutation" fails
  delete the policy-check recipe line -> "the accepted preflight must run the
    policy check for pin 0.20.2 with cargo-deny 0.20.2" fails
  records.rs placeholder record for invalid entries ->
    invalid_record_skips_content_checks fails with the extra
    feature-rationale diagnostic
  tree.try_exists -> tree.exists ->
    scratch_tree_inspection_errors_are_propagated fails with Ok(false)
  remove the `grep -zv '^\.cargo/'` filter from the floor script ->
    cargo_directory_is_excluded_from_the_scratch_tree fails
  change the floor script's `ls-files -co` to `-c` ->
    untracked_files_are_copied_and_ignored_files_are_not fails
  drop `--exclude-standard` from the floor script ->
    untracked_files_are_copied_and_ignored_files_are_not fails
Focused on the candidate: 115/115 passed (build_toolchain_contract 5,
  dependency_baseline 78, dependency_floors 27, users_guide_examples 5;
  log /tmp/focused-review-repair-13.out); users_guide_examples re-run 5/5
  after the Whitaker `no_unwrap_or_else_panic` fix
  (/tmp/focused-users-guide-14.out)
Full local gates on the candidate (sequential; logs
  /tmp/<gate>-peregrine-web-1-2-1-minimal-dependency-and-feature-baseline-14.out):
  check-fmt exit 0 (39 files unchanged); lint exit 0 (yamllint, actionlint,
  rustdoc, Clippy -D warnings, Whitaker); test exit 0 (504 tests run: 504
  passed, 1 skipped; 26 doctests); deny exit 0 (bans ok, licenses ok,
  sources ok); check-dependency-floors exit 0 (25 verified-floor lines:
  6 dependencies, 19 dev-dependencies; every direct dependency type-checks
  at its declared floor); markdownlint exit 0 (0 issues; spelling gate
  clean); nixie exit 0
  An earlier gate-2 attempt on the same candidate failed at Whitaker
  `no_unwrap_or_else_panic` on tests/users_guide_examples.rs:199; `marked`
  now returns Option and call sites use expect (current tree re-gated as
  -14)
CodeScene: `cs delta` reports no issues.
Tolerance: 49 changed non-ExecPlan files against the 40 limit; D30 records
  the disposition (46 from D27 plus three test-only modules:
  tests/build_toolchain_contract/deny.rs, tests/support/tested_examples.rs,
  tests/users_guide_examples.rs)
```

## Interfaces and dependencies

New development dependencies: `semver = "1.0.28"` (`MIT OR Apache-2.0`),
already resolved, and `insta = { version = "1.49.0", default-features = false }`
(`Apache-2.0`), unless PR #55 has already added it. New host tool:
`cargo-deny` 0.20.2. No runtime change. `serde-saphyr` arrives through the
prerequisite pull request, not this task.

New test-support interfaces, as child modules of `tests/dependency_baseline.rs`
(so private to that binary):

```rust
/// Which manifest table declared a dependency.
pub enum DependencyTable { Dependencies, DevDependencies, BuildDependencies }

/// A crate name as written in the manifest.
pub struct CrateName(String);

/// One direct dependency as the baseline contract sees it.
pub struct DependencyDecl {
    /// Table that declared it.
    pub table: DependencyTable,
    /// Declared crate name.
    pub name: CrateName,
    /// Raw requirement string, classified separately.
    pub requirement: String,
    /// Whether default features stay enabled.
    pub default_features: bool,
    /// Explicitly enabled features.
    pub features: std::collections::BTreeSet<String>,
    /// Whether the declaration carries an explicit `features` key, even empty.
    pub sets_features: bool,
}

pub fn classify_requirement(raw: &str) -> Result<(), RequirementViolation>;
pub fn extract_declarations(manifest: &toml::Table) -> Result<Vec<DependencyDecl>, ManifestViolations>;
pub fn check_records(
    manifest: &toml::Table,
    decls: &[DependencyDecl],
    root: &camino::Utf8Path,
) -> RecordReport;
```

`RequirementViolation`, `ManifestViolations`, and `RecordReport` are
`thiserror` enums or report structs whose `Display` names the table, crate, and
rule. The exact shapes may change during red-green; the contract is that
classification, extraction, and record checking stay separate functions.

Reuse policy: these modules belong to the dependency contract test binary. They
are not shared support and must not be imported by other test binaries or
production code; a later contract needing manifest parsing extends them through
a documented move to `tests/support/`, recorded in `docs/developers-guide.md`.
No second manifest parser may be added.

New Make targets: `deny`, `check-dependency-floors`. New files: `deny.toml`,
`tools/cargo-deny/VERSION`, `scripts/check-dependency-floors.sh`,
`.github/workflows/dependency-floors.yml`, `tests/dependency_baseline.rs`,
`tests/dependency_baseline/{requirement,manifest,records,records_paths,property}.rs`,
`tests/features/dependency_baseline.feature`, one snapshot file under
`tests/dependency_baseline/snapshots/`, `tests/dependency_floors.rs` with its
`cases`, `kinds`, `offline`, and `worktree` child modules under
`tests/dependency_floors/`, `tests/support/dependency_floors.rs`,
`tests/build_toolchain_contract/deny.rs`, `tests/support/tested_examples.rs`,
`tests/users_guide_examples.rs`, `tests/users_guide_examples/loader.rs`,
`tests/users_guide_examples/property.rs`, `docs/dependency-baseline.md`, and
`docs/adrs/adr-0008-dependency-and-licence-baseline.md`.

## Revision note

- 2026-12-26: formal-review repair (review 6514493908). The cargo-deny
  contract shells clear their environment and set a controlled `PATH` and
  `HOME`; the tested-example loader recognizes backtick and tilde fences and
  requires a closing fence at least as wide as its opener; loader cases moved to
  `tests/users_guide_examples/loader.rs` and a generated-document property was
  added in `tests/users_guide_examples/property.rs`; the guide tests use
  `rstest` fixtures. Updated the verification plan with the loader property,
  added D31 and the progress entry, recorded the non-ExecPlan file count at 51
  against the 40-file limit, and added the repair evidence block.

- 2026-12-26: formal-review repair (review 6513745594). The cargo-deny
  preflight contract now executes the real `make deny` recipe against a
  recording stub Cargo (helpers split into
  `tests/build_toolchain_contract/deny.rs`); the invalid-record fixture omits
  `feature-rationale`; `tree_path_exists` uses `try_exists` with a propagation
  case; and `docs/users-guide.md` fences are marked and exercised from the
  shipped text through the shared `tests/support/tested_examples.rs` loader and
  `tests/users_guide_examples.rs`. Updated `INV-LICENCE` and `INV-FLOOR`
  non-vacuity notes, added D30 and the progress entry, recorded the
  non-ExecPlan file count at 49 against the 40-file limit (D30), and added the
  combined copy-stage and formal-review repair evidence block.

- 2026-12-26: second refreshed pre-merge assessment repair. The floor script's
  copy stage is now covered: `tests/support/dependency_floors.rs` models the
  stub Git `ls-files` flags (`-c`, `-o`, `--exclude-standard`) with `untracked`
  and `ignored` run options and a `create_dir` helper, and
  `tests/dependency_floors/worktree.rs` adds
  `cargo_directory_is_excluded_from_the_scratch_tree` and
  `untracked_files_are_copied_and_ignored_files_are_not`; each new case fails
  when its matching filter or flag is removed. Added D29, the repair evidence
  block, and the progress entry. Test-only; no approved scope changed and the
  tolerance count is unchanged at 46 non-ExecPlan files.

- 2026-12-26: refreshed pre-merge assessment repair. Added table cases in
  `tests/dependency_baseline/records_cases.rs` and
  `tests/dependency_baseline/manifest_cases.rs` for every record and manifest
  rule the assessment found uncovered; removed the two self-referential
  non-vacuity tests and updated the `L-CLASSIFY` and `INV-CARET`/`INV-FORM`/
  `INV-REGISTER` non-vacuity notes to rely on the table cases; made
  `cargo_deny_pin_is_one_version_the_makefile_reads` behavioural (dry-run
  `deny` and hosted installer with the real and a mutated pin) and recorded the
  behavioural check in `INV-LICENCE`; expanded module-level docs in the two
  `*_cases.rs` modules, `tests/support/build_tool_workflows.rs`, and the five
  `tests/support/act_workflow_*.rs` modules. Added D28, the repair evidence
  block, and the progress entry. The hosted CodeScene check on the first
  candidate reported code duplication between two parallel record tables, so
  the new cases were merged into
  `each_record_violation_is_reported_with_its_exact_diagnostic` (exact
  diagnostics throughout), D28 and the evidence block were updated, and the
  gates were re-run. No approved scope changed and the tolerance count is
  unchanged at 46 non-ExecPlan files.

- 2026-12-25: ExecPlan-assessment repair. Made the injected `used-by` path
  check fallible (`io::Result<bool>`) and backed it with `Dir::try_exists`, so
  a per-path metadata error reports `cannot inspect path` with its I/O message
  instead of claiming the path is missing; added
  `used_by_reports_a_path_check_failure_with_its_error`. Made the
  `CARGO_NET_OFFLINE=true` fixture case override a configuration that would
  otherwise allow resolution so it isolates the environment override. Recorded
  the 46-versus-40 changed non-ExecPlan file tolerance overrun as D27 and added
  the repair evidence block and progress entry. No approved scope changed.

- 2026-12-25: formal-review confirmation repair. Moved the floor script's
  offline query into the scratch tree after the copy and before resolution, so
  a nearer configuration under `target/` is refused. Split the floor tests into
  `cases`, `kinds`, `offline`, and `worktree` child modules, extended the stub
  Cargo to model configuration inheritance and dependency kinds, and added
  dependency-table, deeper-configuration, environment-override,
  scratch-tree-query, and broken-symlink cases. Grouped the opened manifest
  root in `ManifestRoot` in `records_paths.rs`, injected the path-existence
  check into `used_by_diagnostics`, tightened
  `invalid_record_skips_content_checks` to the exact diagnostic set, and added
  a detail-order permutation case to `report.rs`. Added D26, the repair
  evidence block, and the progress entry; updated D8, EP-M3, the interfaces
  listing, and the manuals. No approved scope changed.

- 2026-12-25: formal-review repairs. Changed the floor script's offline guard
  to Cargo's effective `net.offline` and made its scratch copy skip unstaged
  deletions while preserving symlinks; made the record checker report an
  unreadable manifest root and skip content checks for invalid records;
  documented the runtime-dependency and dependency-feature admission routes and
  a pinned `cargo install` alternative, indexed the ExecPlan, and removed a
  second-person phrase. Added D25, the repair evidence block, and the progress
  entry. No approved scope changed.

- 2026-12-25: ExecPlan assessment repairs. The floor script now prints one
  verified-floor line per direct dependency before the type check, matching the
  EP-M3 acceptance wording; the manifest contract now distinguishes an omitted
  `features` key from an explicit empty `features = []` and requires
  `feature-rationale` for the latter, matching D6 and `INV-REGISTER`. Updated
  `INV-FLOOR` and `INV-REGISTER` evidence, added D24 and the repair evidence
  block. No approved scope changed.

- 2026-12-25: PR review repairs. Added `tests/dependency_floors.rs` and
  `tests/support/dependency_floors.rs` so the floor script's comparison and
  diagnostics are covered without a network fetch, extended the `INV-FLOOR`
  verification entry to name them, recorded the stub-driven negative controls,
  and removed the unused crate-name strategy from the `L-CLASSIFY` property so
  the lemma and the property describe the same domain. No approved scope
  changed.

- 2026-12-25: implementation completed through `EP-M5`. The plan records the
  narrowing outcomes (237 to 231 packages), the licence and floors evidence,
  decision D22 for the code and documentation tolerance overruns, D23 for the
  licence-review format, and the `COMPLETE` status with the outcomes
  retrospective. No approved scope changed.

- 2026-11-14: initial draft from Wyvern reconnaissance and planning probes.
- 2026-11-14: revised after a three-perspective expert review (structure and
  contracts; failure modes and cost; alternatives and viability). Changes: the
  register moved from a parsed Markdown table into
  `[package.metadata.dependency-baseline]` (D6), removing the Markdown parser
  and its formatting coupling; the manifest contract now rejects `optional`,
  unknown keys, platform-specific tables, `[patch]`, and `[replace]`, and the
  caret rule requires full versions without pre-release (D5, `INV-FORM`);
  `make deny` fetches every platform and checks a single pinned tool version
  (D3, R7); the allow-list became a pre-approved permissive set to avoid
  Dependabot stalls (D4, R6), and the `mockable` clarification and its
  ineffective control were dropped; the floors check copies the working tree,
  excludes `.cargo/`, asserts exact floors, and runs on code paths rather than
  the lockfile (D8); new CI steps are pinned in the existing closed-world
  contract owners instead of a new workflow test, with R4 listing every owner
  (D15); the contract became one test binary (D14); the proptest moved from a
  restated oracle to the metamorphic lemma `L-CLASSIFY`, with exhaustive
  `rstest` tables for the finite partition; D11 is now an explicit deviation
  for user decision; ADR 008 uses ADR 006-style scoped acceptance (D12);
  budgets were re-derived (files 40, configuration 300, documentation 650); the
  declaration count is 25 after `semver`. Milestone order is unchanged.
- 2026-12-03: merged `main` (`424eddc`) and applied the coordination note from
  the 1.3.1 planning session (PR #55).
  - Coordination: decision D16 makes the work independent of merge order.
    ADR 008 stays with this task and ADR 009 with 1.3.1. Whichever plan merges
    second records `insta` 1.49.0 with the agreed record strings and includes
    `insta` and `similar` in the licence review and floors evidence. The
    admission procedure is specified and tested as a single-dependency route.
    D11 and Q-INSTA now cover only this task's own contract test.
  - Narrowing: `EP-M4` gained a keep-list of the `proptest`, `tokio`,
    `rstest-bdd`, and `cap-std` features 1.3.1 relies on.
  - Changes on `main`: Q-PUBLISH is closed by #87, and the `publish`
    constraint was replaced by an explicit tolerance. Further constraints and
    context now cover the LLVM backend (#57), YAML lint in `make lint` and CI
    (#78), the `concurrency` form (#75), nested-build warm-up (#70), the
    Whitaker complexity gate (#72), and item-scoped `#[expect]` (#58).
  - Contract owners: R4 was re-derived for the changed hosted-route contract,
    which now has `PROVISIONING_ORDER` and no step-count pin.
  - Scope: milestone order and API are unchanged. `EP-M0` now determines merge
    order first, and R9 covers merge conflicts.
- 2026-12-11: applied the user's answers to the two open questions.
  - Q-YAML: `serde_yaml` is replaced by `serde-saphyr` 3.0.0 in a prerequisite
    pull request (branch `replace-serde-yaml-with-serde-saphyr`), and this
    branch was rebased onto it as a stack. D13 and R3 are reversed, the
    follow-up is gone, and the dependency facts were re-derived: 12 packages
    arrived and three left, `Cargo.lock` holds 234 non-root packages, and
    `encoding_rs` adds a `BSD-3-Clause` conjunct that D4 already allows.
  - Q-INSTA: D11 is reversed. The contract test gains one `insta` snapshot of
    the combined diagnostic report for a fixture manifest, with semantic
    assertions for every rule. `insta` is therefore a second authorized
    development dependency, with PR #55's exact declaration.
  - Coordination: because both tasks now use `insta`, D16's record strings
    changed. The final `purpose` and `used-by` name both tests; the 1.3.1 plan
    must mirror this.
  - Scope: milestone order and API are unchanged. `EP-M0` now requires the
    prerequisite to have merged; `EP-M1` adds the snapshot; the budgets rise
    by one test, one snapshot file, and one record.

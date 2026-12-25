# Architectural decision record (ADR) 008: Maintain the dependency and licence baseline

## Status

Accepted as the repository's dependency-admission policy. It does not answer
terms of reference Q5 or make a support commitment. The deciding authority is
`leynos`, the owner named in terms of reference Q6.

## Date

2026-12-25.

## Context and problem statement

Roadmap task 1.1.3 added the experimental specimen under `src/spike/` and
recorded a one-off review of its direct dependencies, their licences, and their
features in
[the spike ledger](../resource-policy-ownership-spike.md#dependency-review).
That ledger freezes the review as historical evidence and states that task
1.2.1 owns the maintained dependency and feature baseline. Nothing then
re-checked the review: a contributor could add a dependency, widen its
features, write a non-caret requirement, or leave a caret floor that did not
compile without any gate failing, and the term "supported baseline" was defined
nowhere.

The repository needs a policy that keeps a dependency admission verifiable at
the moment it is proposed and re-verifiable later, without turning an advisory
or a routine transitive update into a blocker for the repository's security
updates.

## Decision drivers

- Every direct dependency decision should be reviewable in the same diff as
  the declaration that needs it, and should not silently drift.
- A caret requirement promises that the code works at the lowest admitted
  version, so each declared floor must be honest.
- The build and test graph includes development and platform-specific
  packages, and those enter the build even though they do not ship.
- Advisories and licence policy have different failure modes and owners:
  advisories change without a repository change, while licences depend on the
  lockfile alone.
- `leynos` holds the decision authority (`docs/terms-of-reference.md` Q6), and
  the compiler floor remains open (Q5).

## Requirements

- `REQ-CARET`: every direct requirement is a single caret comparator with
  explicit major, minor, and patch numbers and no pre-release.
- `REQ-FORM`: every declaration uses a reviewed form and source, with no
  platform-specific dependency table, `[patch]`, or `[replace]`.
- `REQ-FLOOR`: resolving each direct requirement at exactly its floor
  type-checks every target and feature.
- `REQ-LICENCE`: every resolved package's licence, on every platform and
  including development dependencies, is satisfiable by the ISC-compatible
  allow-list, and a dated review records what is present.
- `REQ-REGISTER`: every direct dependency carries a record of its purpose, its
  users, and its feature rationale.
- `REQ-FEATURES`: the crate's feature surface is explicit; a feature first
  appearing activates design §11's feature-matrix rule, and dependency features
  are the smallest set the gates need.
- `REQ-BASELINE`: the supported baseline is defined, and the repository gates
  pass on it.

## Options considered

| Option                          | Form                                                          | Benefit                                 | Cost                                           |
| ------------------------------- | ------------------------------------------------------------- | --------------------------------------- | ---------------------------------------------- |
| Re-record the spike tables once | A Markdown review refreshed by hand                           | Cheapest first step                     | Stops being true at the next dependency change |
| Enforce an exact licence set    | Deny anything not present in today's graph                    | Tight today                             | Blocks routine grouped Dependabot updates      |
| Policy plus mechanical guards   | ADR, in-manifest register, contract, licence and floor checks | Drift fails the gate that owns the fact | More repository-owned test and script code     |

_Table 1: Approaches to a maintained dependency baseline._

The first option meets "recorded" but not the reproducibility goal G4. The
second treats a routine transitive addition as a policy failure and stalls the
security fixes that arrive with it. The third is selected.

## Decision outcome

The repository maintains the dependency and licence baseline as follows.

### Supported baseline

The supported baseline is the toolchain pinned in `rust-toolchain.toml` on a
native `x86_64-unknown-linux-gnu` host, with the committed `Cargo.lock`,
building every target with all features. It is what the gates verify, not a
support commitment, and `Cargo.toml` declares no `rust-version`. The dated
record in [the dependency baseline](../dependency-baseline.md) states the
pinned toolchain, backend, and flags at each revision.

### Caret requirements and honest floors

Every direct requirement is a single full caret comparator: operator `^` (the
bare `1.2.3` form is equivalent), explicit major, minor, and patch numbers, and
no pre-release. A dependency's floor is the lowest version its requirement
admits, and a floor is honest only when the code compiles against exactly that
version. A disabled or dishonest floor is raised only to the lowest passing
version through a reviewed change; a runtime floor that fails is escalated
rather than raised automatically.

### Licence and source boundary

A pre-approved allow-list of permissive, ISC-compatible licences bounds the
graph: `0BSD`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`,
`BSD-3-Clause`, `BSL-1.0`, `CC0-1.0`, `ISC`, `MIT`, `MIT-0`, `Unicode-3.0`,
`Unicode-DFS-2016`, and `Zlib`. Copyleft identifiers, non-OSI identifiers, and
unknown licences stay denied. Development and platform-specific packages are
reviewed, and the review is recorded as a dated listing in
[the dependency baseline](../dependency-baseline.md). Advisory auditing remains
separate: a newly published advisory must not block a grouped update.

### In-manifest register

Every direct dependency carries a record in
`[package.metadata.dependency-baseline.<table>.<crate>]` with its `purpose`, its
`used-by` paths, and, where the declaration customizes features, a
`feature-rationale`. The register lives beside the declaration so both change
in one diff.

### Tool version rule

The `cargo-deny` version is pinned once in `tools/cargo-deny/VERSION` and
consumed by the licence gate. Bumping the tool is its own reviewed change, not
part of an unrelated dependency update.

### Non-registry source exception

All direct dependencies come from crates.io. A dependency from another registry
or a Git source is admitted only by a reviewed change that names the source,
explains why crates.io is unsuitable, and records the exception in this
decision record; a later task that needs `vstd` or another non-registry crate
uses that route if it is not on crates.io.

The mechanics — target names, the register contract, the admission procedure,
and the runbooks for licence failures, floor failures, Dependabot updates, and
tool bumps — are in
[the developers' guide](../developers-guide.md#dependency-baseline).

## Goals and non-goals

- Goals:
  - make a dependency admission verifiable in the same change that proposes
    it;
  - make a licence, requirement, record, or floor violation fail the gate
    that owns that fact;
  - keep unrelated security and update traffic unblocked by policy noise.
- Non-goals:
  - selecting the framework's HTTP stack or any future dependency family;
  - answering terms of reference Q5 or publishing a support policy;
  - replacing `cargo audit` or `cargo-vet`, or adopting a decentralized trust
    model;
  - gating the experimental spike behind Cargo features.

## Known risks and limitations

- The floors check resolves against the live crates.io index, so a new
  upstream release or a yanked floor can fail it without a repository change.
  It is not a required check, and the maintainer (`leynos`) triages it from the
  runbook.
- A transitive licence outside the allow-list can block a grouped update.
  The runbook amends the allow-list on `main` through review and rebases the
  update, rather than editing the bot's branch.
- A tool bump can change how `cargo metadata` output is read or how an SPDX
  identifier is classified; the single pin and its own reviewed change keep
  that visible.
- The baseline record is dated and becomes stale as the lockfile moves; the
  mechanical gates, not the document, are the day-to-day authority.

## Architectural rationale

The policy keeps each fact with one primary mechanical owner: the manifest
contract owns requirement form, declaration form, records, and the feature
surface; the licence gate owns licences and sources; the floors check owns
floor honesty. Checks that overlap — a non-registry source, for instance — are
deliberate defence in depth. This aligns with the project's preference for
reproducible checks and explicit boundaries, and it leaves framework dependency
selection to the slices that bring evidence for it.

## References

- [Dependency baseline](../dependency-baseline.md)
- [Developers' guide: dependency baseline](../developers-guide.md#dependency-baseline)
- [Technical design §12](../peregrine-design.md#12-dependencies-evolution-and-remaining-decisions)
- [Resource-policy and ownership spike](../resource-policy-ownership-spike.md)
- [Terms of reference](../terms-of-reference.md)
- [ExecPlan: minimal dependency and feature baseline][execplan]

[execplan]: ../execplans/1-2-1-minimal-dependency-and-feature-baseline.md

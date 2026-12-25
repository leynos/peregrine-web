# Documentation contents

[Documentation contents](contents.md) is the index for Peregrine Web's
documentation set.

## Project guides

- [User guide](users-guide.md) explains how to use the generated project and
  its public build and test commands.
- [Migration guide: v0.1.0 to v0.2.0](v0-2-0-migration-guide.md) explains what
  the experimental `peregrine_web::spike` surface means for existing consumers.
- [Developer guide](developers-guide.md) explains the local workflow and
  implementation tooling for contributors.
- [Repository layout](repository-layout.md) explains the generated project's
  top-level files, directories, and ownership boundaries.
- [Documentation style guide](documentation-style-guide.md) defines the
  spelling, structure, Markdown, Architecture Decision Record (ADR), Request
  for Comments (RFC), and roadmap conventions used by this documentation set.

## Product direction and design

- [Terms of reference](terms-of-reference.md) defines the intended users,
  goals, scope, assumptions, and unresolved decisions from the source papers.
- [Technical design](peregrine-design.md) proposes the resource, lifecycle,
  body, transport, and verification contracts.
- [Potential GIST roadmap](roadmap.md) links Goals, Ideas, Steps, and Tasks to
  review-sized delivery slices and observable success criteria.
- [ADR 001: Resource-aware lifecycle](adrs/adr-0001-resource-aware-lifecycle.md)
  records the proposed choice to own the inner middleware pipeline.
- [Compiler ownership experiment](polonius-ownership-experiment.md) compares
  old-checker-compatible and exclusive Polonius/new-solver designs with code
  examples, measured acceptance, and adoption criteria.
- [ADR 002: Compiler ownership experiment](adrs/adr-0002-compiler-ownership-experiment.md)
  records the proposed experiment and the conditions for a compiler commitment.
- [Compiler probe evidence](compiler-probe-evidence.md): complete isolated
  compiler fixtures and recorded outcomes.
- [Polonius ownership design review](polonius-design-review.md): six-perspective
  findings, pre-mortem, and adoption conditions.

- [Actix v2a middleware case study](actix-v2a-middleware-case-study.md) compares
  implemented and proposed extensions, including where middleware adds friction.
- [ADR 003: HTTP integration boundaries](adrs/adr-0003-http-integration-boundaries.md)
  records proposed typed-input, request-fact, rendering, and service boundaries.

- [Hexagonal application case study](hexagonal-application-case-study.md)
  compares Corbusier, Wildside, and Episodic and defines boundary experiments.
- [ADR 004: Application port boundaries](adrs/adr-0004-application-port-boundaries.md)
  records proposed resource injection, context, operation, and lifespan rules.

- [Correlation and Pachislot extension design](pachislot-extension-design.md)
  explains correlation policy, owned upgrades, AsyncAPI mapping, and
  compatibility.
- [ADR 005: Protocol extension ownership](adrs/adr-0005-extension-and-upgrade-boundaries.md)
  records the proposed boundary between HTTP and long-lived session processing.

- [ADR 006: Extension-interface stabilization](adrs/adr-0006-extension-interface-stabilization.md)
  requires independent consumers and complete generality evidence before
  experimental interfaces stabilize.

- [Roadmap 1.1 plan](execplans/1-1-resolve-decisions-to-mitigate-api-rework.md)
  records the Mornington proving ground, explicit pilot-owner acceptance
  separately from plan approval, and the lifecycle/configuration specification
  and acceptance evidence for tasks 1.1.1 and 1.1.2.

- [Resource-policy and ownership spike plan](execplans/1-1-3-compile-resource-policy-and-async-ownership-spike.md)
  defines the compilation, body-adapter, and async ownership evidence for
  roadmap task 1.1.3.
- [Dependency-baseline plan](execplans/1-2-1-minimal-dependency-and-feature-baseline.md)
  records the in-manifest register, licence gate, caret-floor check, and
  feature-narrowing evidence for roadmap task 1.2.1.
- [Resource-policy and ownership spike evidence](resource-policy-ownership-spike.md)
  records the pinned compiler posture, the compile witnesses, and the limits of
  what the spike establishes.
- [Service-injection experiment plan][si-plan] defines the three
  resource-wiring arms, the pre-registered measurement rules, and the milestone
  evidence for roadmap task 1.3.1.
- [ADR 007: Resource-policy and body-erasure boundary](adrs/adr-0007-resource-policy-and-body-erasure-boundary.md)
  records the tested provisional shapes and their rejected alternatives,
  without accepting the policy vocabulary or a public API.
- [Service-injection experiment (E1)](service-injection-experiment.md) records
  the pre-registered rules, compile evidence, measured change surface, and
  comparator verdicts for resource-held application services.
- [ADR 009: Choose resource service storage][adr-009] records the retained
  generic boundary, the permitted erased alternative, and what roadmap 2.1.2
  must hold constant.
- [ADR 008: Maintain the dependency and licence baseline](adrs/adr-0008-dependency-and-licence-baseline.md)
  records the dependency-admission policy: caret requirements and honest
  floors, the licence and source boundary, the in-manifest register, and the
  non-registry source exception route.

## Rust reference material

- [Reliable testing in Rust via dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  explains how to keep tests deterministic by injecting environment, clock,
  filesystem, and other external dependencies.
- [Rust doctest Don't Repeat Yourself guide](rust-doctest-dry-guide.md)
  explains how to write maintainable, executable Rust documentation examples.
- [Rust testing with `rstest` fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based, parameterized, and asynchronous testing with `rstest`.
- [`rstest-bdd` user's guide](rstest-bdd-users-guide.md) explains how to bind
  Gherkin scenarios to Rust tests with `rstest-bdd`.

## Engineering practice

- [Dependency baseline](dependency-baseline.md) records the supported
  baseline, the dated licence review, the caret-floor evidence, and the feature
  posture that the dependency gates verify.
- [Complexity antipatterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  explains cognitive complexity, the bumpy-road antipattern, and refactoring
  approaches for maintainable code.
- [Scripting standards](scripting-standards.md) explains the preferred Python
  scripting stack, command execution patterns, and test expectations for helper
  scripts.

[si-plan]: execplans/1-3-1-compare-concrete-and-erased-service-injection.md
[adr-009]: adrs/adr-0009-resource-service-storage.md

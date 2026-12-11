# Architectural decision record (ADR) 009: Choose resource service storage

## Status

Proposed. This records the measured outcome of experiment E1 (roadmap task
1.3.1). It decides how a resource holds an application service inside a
dyn-compatible `Resource`. It does not decide
[ADR 007](adr-0007-resource-policy-and-body-erasure-boundary.md)'s open
question about whether `Resource` itself stays dyn-compatible.

## Date

2026-12-03.

## Context and problem statement

The [hexagonal application case study](../hexagonal-application-case-study.md)
Table 2 names two ways a resource can hold an application service: a concrete
service behind `Arc<ConcreteTaskService>`, which keeps calls statically
dispatched, or an application-owned dyn-compatible port behind
`Arc<dyn TaskCommands>`, which gives a small substitution boundary at the cost
of an explicit async erasure strategy and `Send` futures. The same table states
that neither option makes native async trait methods dyn-compatible and that
neither Polonius nor the new solver supplies missing `Send`, `Sync`, ownership,
or object-safety guarantees.

[ADR 004](adr-0004-application-port-boundaries.md) proposes that registration
accepts resources containing concrete services or application-owned ports, so
the router's resource erasure does not force service erasure. It also requires
concrete and erased options to stay in the same bounded fixture. Hypothesis H1
claims that resource-local injection reduces wiring and the number of files
changed when one dependency is added, compared with a fair Actix façade and a
Falcon-style resource baseline.

E1 built one task-viewing specimen with three resource arms over the existing
`peregrine_web::spike` seam, added one driven and one driving dependency in
separately recorded commits, measured the change surface under rules fixed
before measurement, and compared the result with written Actix, Wildside-style,
and Falcon comparators. The evidence is in the
[experiment ledger](../service-injection-experiment.md); the specimen is
`examples/service_injection/`.

## Decision drivers

- Application ports and business values must not depend on Peregrine or HTTP
  types (axiom A1). Framework convenience must preserve visible dependencies
  and ordinary control flow without a service container, generic repository,
  universal context trait, or transaction middleware (axiom A4).
- A resource must be `Send + Sync + 'static` and register as
  `Arc<dyn Resource>`; heterogeneous resources must share one registration and
  invocation path.
- Every port future must carry a visible `Send` bound, and every invocation
  future must be `Send`.
- Each dependency must be a constructor argument, so omitting one is a compile
  error rather than a request-time failure.
- The roadmap says to retain the clearer boundary if generic resource wiring
  brings no benefit, so the decision rule was fixed before measurement.
- Dynamic dispatch and future allocation are accepted costs, per the terms of
  reference; static dispatch is not a benefit the project values on its own.

## Requirements

The requirements and their trace links are in the ExecPlan's
`Conformance basis`; E1's evidence maps them as follows.

- `REQ-heterogeneous`: arms G, H, and E register and run through one
  `ResourceRunner` and one `Vec<Arc<dyn Resource>>`.
- `REQ-explicit-bounds`: every port future is `Send`; the erased ports use a
  handwritten `PortFuture` alias rather than a macro that hides the bound.
- `REQ-visible-deps`: each dependency is a positional constructor argument.
- `REQ-port-independence`: the specimen's application module imports no
  Peregrine, HTTP, or adapter type.
- `REQ-arm-equivalence`: all arms produce the same observable outcome for the
  same store and request.
- `REQ-measure`: files changed, sites changed, authored forwarding functions,
  and the missing-dependency diagnostic are measured for each arm and scenario
  and compared with four comparators.
- `REQ-retain`: the clearer boundary is retained and recorded; generic wiring
  is kept only if it shows a benefit.
- `REQ-handoff`: the port shape, erasure strategy, and fixtures that roadmap
  2.1.2 must hold constant are fixed below.

## Options considered

| Option             | Shape                                                  | Benefit                                                                   | Cost                                                                     |
| ------------------ | ------------------------------------------------------ | ------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Arm G              | `TasksResource<S: ?Sized + TaskQueries>` over `Arc<S>` | No additional boxed future for port dispatch; static dispatch; no bridges | Two generic parameters once a second port is added; no substitution seam |
| Arm H              | `TasksResource<dyn DynTaskQueries>`                    | Case study's generic-over-erased shape                                    | Reverse bridges; generic parameters                                      |
| Arm E              | `ErasedTasksResource` over `Arc<dyn …>`                | Constructor names the ports; no type parameters                           | Forward bridges for every native implementation; boxed futures           |
| `async-trait` port | `#[async_trait]` on the erased port                    | Less code                                                                 | Hides the `Send` bound in macro expansion                                |
| `dynosaur`         | Generated dyn-compatible wrapper                       | Ergonomic                                                                 | New dependency for the same bridge                                       |

_Table 1: Storage options and erasure strategies considered._

Native dyn-async (`async fn` in traits behind `dyn`) remains unstable and
incomplete, so it was not a candidate for a pinned-nightly experiment.

## Decision outcome

Retain generic resource wiring as the documented default:

```rust
pub struct TasksResource<S: ?Sized + TaskQueries, A: ?Sized + TaskAnnotations> {
    tasks: Arc<S>,
    annotations: Arc<A>,
    state: Arc<()>,
    policy: Policy,
}
```

Concrete storage (arm G) avoids the additional boxed future for port dispatch
and the forward bridge where the application does not need a substitution seam.
The service is still `Arc`-held, and the responder future is boxed by
`async-trait` in every arm. The dyn instantiation (arm H) keeps the case
study's substitution boundary and is reached through forward and reverse
bridges. `ErasedTasksResource` (arm E) remains permitted where an application
needs an object-safe, non-generic constructor, but it is not the default.

The pre-registered rule retains generic wiring when it is no worse than arm E
on every primary measure in both scenarios and strictly better on at least one.
`S-driven` tied at zero. In `S-driving`, generic wiring (the better of arms G
and H on each measure) was no worse on forwarding functions (both zero) and on
the missing-dependency diagnostic (both name the port trait), and it was
strictly better once both shared commits were included: 8 files and 17 sites
against arm E's 9 and 19. The generic constructor's arity diagnostic names
`TaskAnnotations` through its `A: ?Sized + TaskAnnotations + 'static` bound, so
the diagnostic measure did not separate the arms as the plan anticipated.

The rule's wording is ambiguous between "strictly better in each scenario" and
"strictly better once across the scenarios". `S-driven` is fully shared and
ties; the per-scenario reading would select arm E. On 2026-12-11 the plan owner
reviewed both readings and **accepted the across-scenarios reading**: generic
wiring is retained when it is no worse in both scenarios and strictly better on
at least one measure across them. The per-scenario reading is recorded here as
the rejected alternative; the ambiguity is settled for the 2.1.2 replay.

## Consequences

- A resource's dependencies are explicit constructor arguments and the compiler
  rejects a missing one at the call site; no request-time lookup or fixture
  fallback exists.
- Heterogeneous registration still erases only the resource, never the service.
  Applications choose per resource whether to instantiate the generic resource
  concretely or over `dyn` ports.
- A dependency held by a dyn instantiation costs one boxed future per call and
  one bridge per port direction. The ledger records the bridge artefacts
  separately from application forwarding functions.
- The constructor carries one type parameter per dependency. Arm E trades those
  parameters for a forward bridge and a non-generic constructor.
- H1 is revised: resource-local injection removes the application-wide façade
  and its per-operation forwarding method and moves missing-dependency
  detection to compile time, but it changes more files than Actix's
  resource-local `Data`, Falcon's constructor injection, and the bundle
  comparators for this dependency shape.

## Fixed for 2.1.2

Roadmap 2.1.2 must re-run the following under both compiler variants (Polonius
off and on) without changing the shapes:

- Native ports return `impl Future + Send + 'a`, with the lifetime tied to the
  context and the service borrow:
  `TaskQueries::view<'a>(&'a self, &'a RequestContext, TaskId)`, and the same
  shape for `TaskAnnotations::count`.
- The erased ports are dyn-compatible and return the application-owned
  `PortFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>`.
- The forward bridge is `impl<T: NativePort> ErasedPort for T` and keeps the
  implicit `Sized` bound; the reverse bridge is
  `impl NativePort for dyn ErasedPort`.
- `Send` appears in the native port return type, in `PortFuture`, in both
  bridges' boxed futures, and in the resource responder through `async-trait`.
- The pass fixtures
  `tests/ui/service_injection/pass/heterogeneous_service_storage.rs`,
  `generic_only_native_port.rs`, and `erased_only_port.rs` must compile
  unchanged, and the negative fixtures must keep their reviewed `.stderr`
  baselines.
- The driven read ports are explicitly fallible:
  `TaskRepository::find` and `AnnotationStore::count` return
  `Result<_, StoreError>`, and `AnnotationService` re-applies the task tenant
  rule through the task repository. The 2.1.2 replay keeps those outputs and
  accepts regenerated baselines only after reviewing the diagnostic change.
- E1 was measured with `rustc 1.101.0-nightly (249c1e4e3 2026-11-05)` from the
  `nightly-2026-11-06` toolchain, development profile, LLVM backend, shared
  compile admission, and the repository's recorded `polonius-alpha` posture (no
  explicit `-Zpolonius`).

## Scope and non-goals

- This ADR decides service storage inside a dyn `Resource`. It does not decide
  whether `Resource` stays dyn-compatible; that remains ADR 007's question for
  the phase 2 comparison.
- It makes no runtime-performance or code-size claim.
- It does not accept the policy vocabulary or enforcement surface; terms of
  reference Q3 and Q5 still own those.
- It adds no service container, locator, type-keyed registry, request-time
  lookup, `dyn Any` discovery, or implicit fixture fallback.

## Known risks and limitations

- The specimen is one bounded read use case. Mutation, unit-of-work, and a
  non-HTTP driver remain roadmap 1.3.2.
- The comparator sketches are uncompiled documentation; counts labelled
  "observed, not normalized" are not like-for-like builds.
- The compile fixtures are tied to the pinned nightly; a compiler change can
  alter a reviewed `.stderr` baseline even when acceptance is unchanged.
- Arm E's best case (a service implementing the erased port directly, without
  the forward bridge) is compiled as a pass fixture and reported separately;
  the runnable specimen uses the forward bridge so one concrete service serves
  every arm.

## Outstanding decisions

- ADR 007's question about `Resource` dyn-compatibility remains open.
- Roadmap 2.1.2 must re-run the fixed pass fixtures under both compiler
  variants and both solvers.
- Roadmap 1.2.1 owns the dependency baseline; this ADR records E1's one
  admitted crate but does not change that policy.

## References

- [Service-injection experiment (E1)](../service-injection-experiment.md)
- [Hexagonal application case study](../hexagonal-application-case-study.md)
- [ADR 004: Application port boundaries](adr-0004-application-port-boundaries.md)
- [ADR 007: Resource-policy and body-erasure boundary](adr-0007-resource-policy-and-body-erasure-boundary.md)
- [ExecPlan: Compare concrete and erased service injection][execplan]

[execplan]: ../execplans/1-3-1-compare-concrete-and-erased-service-injection.md

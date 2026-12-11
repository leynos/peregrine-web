# Service-injection experiment (E1)

This document is the evidence ledger for experiment E1, roadmap task 1.3.1. It
records the pre-registered shapes and counting rules, the compile-time and
runtime evidence, the measured change surface for three resource-wiring arms
and four framework comparators, and the boundary that
[ADR 009](adrs/adr-0009-resource-service-storage.md) retains. It does not
describe a framework API. The specimen under `examples/service_injection/` is
an experiment, and nothing in it carries a stability promise.

The [hexagonal application case study](hexagonal-application-case-study.md)
defines E1 and hypothesis H1;
[ADR 004](adrs/adr-0004-application-port-boundaries.md) states the proposed
port boundary. Neither has measured the claim that resource-local injection
reduces forwarding and the number of files changed when one dependency is
added. This ledger records that measurement and its limits.

## Purpose

A resource is an inbound adapter that owns the application services it needs,
supplied by an application composition root. The case study names two ways a
resource can hold such a service: as a concrete type with static dispatch, or
through an application-owned trait object with an explicit async erasure
strategy. E1 compiles both, measures the change surface when a dependency is
added, and compares the result with equivalent Actix, Wildside-style, and
Falcon wiring.

## Arms

Three arms share the specimen's application code. Only their resource wiring
differs.

| Arm | Resource shape                           | Service storage                                    | Dispatch               |
| --- | ---------------------------------------- | -------------------------------------------------- | ---------------------- |
| G   | `TasksResource<S: ?Sized + TaskQueries>` | `Arc<S>` with `S = TaskService<R>`                 | Static (monomorphized) |
| H   | `TasksResource<dyn DynTaskQueries>`      | `Arc<dyn DynTaskQueries>` through a forward bridge | Dynamic                |
| E   | `ErasedTasksResource`                    | `Arc<dyn DynTaskQueries>`                          | Dynamic                |

_Table 1: The three measured resource-wiring arms._

Arm G is the generic best case for dispatch: static dispatch and no additional
boxed future for port dispatch. It still holds the service in `Arc`, and the
responder future is boxed by `async-trait` in every arm. Arm H is the case
study's own `TasksResource<dyn TaskCommands>` shape, reached through a reverse
bridge so the generic resource accepts the erased object. Arm E is the
non-generic resource whose constructor names the port trait and which has no
type parameters. Arm E also has a best case where a service implements the
erased port directly with no bridge; that shape is compiled as a pass fixture
and reported as a secondary measure, but the runnable specimen uses the forward
bridge so one concrete service serves every arm.

## Pre-registered measures

The comparison base is `base=$(git merge-base HEAD origin/main)`. Counts are
net lines (additions minus deletions) of committed changes; commit before
counting so new files are included. This ExecPlan file is excluded from every
count. Each category is enforced independently; spare capacity in one never
offsets another.

### Primary measures

For each arm and scenario:

1. Files changed: distinct files under `examples/service_injection/` in the
   shared commit plus that arm's commit (`git show --numstat --format=`).
2. Sites changed: distinct items edited or added (type definitions, impl
   blocks, free functions, constructor call sites), counted from the same
   diffs. This measure does not depend on file layout.
3. Authored forwarding functions: application-authored functions or impl
   methods whose body only calls one other function with the same semantic
   arguments, adding at most boxing, `Arc` cloning, or a type conversion, and
   no decision or projection, on the call path from the adapter responder body
   to the use-case body. Framework dispatch and macro expansion are excluded.
4. Diagnostic names the dependency: yes when the text from the first `error[`
   line up to the next `error` line in that arm's
   `missing_dependency_*.stderr`, including `note:` and `help:` lines, contains
   the port trait identifier (`TaskAnnotations` or `DynTaskAnnotations`);
   otherwise no. Arm H shares arm G's constructor and its result.

### Secondary measures

Reported, not decisive: erasure artefacts (bridge or erased-port methods per
port; arm E's best case without the forward bridge is reported here); type
parameter lists touched; primary error code and diagnostic line count;
missing-dependency detection time (compile, startup, or request); whether a
universal façade, container, or application-context trait was needed (yes or no
with evidence).

### Scenarios

The shapes are fixed before measurement:

- `S-driven`: add a driven `Clock` port (native, `+ Send`) used by
  `TaskService`, which becomes `TaskService<R, C>`; `TaskView` gains an `as_of`
  field.
- `S-driving`: add a driving `TaskAnnotations` port (native, `+ Send`) so the
  response includes an annotation count. `TasksResource<S: ?Sized>` becomes
  `TasksResource<S: ?Sized, A: ?Sized>` with a positional `annotations: Arc<A>`
  constructor argument; `ErasedTasksResource` gains a positional
  `annotations: Arc<dyn DynTaskAnnotations>`. The arm commits add the field,
  constructor argument, and awaited port call while the response body stays
  unchanged; a second shared commit then makes the count part of every arm's
  response at once, so each measurement commit keeps the arms equivalent. The
  `S-driving` shared measure is the union of both shared commits.

Commit discipline: shared commits contain only items every arm uses (native
ports, services, outbound adapters, composition-root wiring of shared
services). Erased ports and both bridges go in the arm H or arm E commit that
first needs them. Each measurement commit carries a trailer
`E1-Measurement: <scenario>/<shared|G|H|E>`.

### Decision rule

Let "generic wiring" be the better of arms G and H on each measure. Retain
generic wiring as the documented default only if, in both scenarios, it is no
worse than arm E on every primary measure and strictly better on at least one.
Otherwise, including any full tie, document arm E (`Arc<dyn Port>` in a
non-generic resource) as the default, with concrete storage permitted where an
application needs it. Arm E is the clearer boundary by declaration made before
measurement, because its constructor names the port trait and it has no type
parameters.

### H1 verdict rule

For each comparator, classify the retained Peregrine arm as "saves" (strictly
fewer files changed and no more authored forwarding functions), "worse" (more
files changed or more authored forwarding functions), or "parity" (otherwise).
H1 is supported only if the retained arm saves against (a) and (d), reaches
parity or better against (b) and (c), and detects a missing dependency no later
than any comparator. Otherwise record H1 as revised, using the per-comparator
verdicts as the revised wording. If a universal façade, container, or
application-context trait was needed, H1 is rejected regardless of counts.

## Fixture evidence

The compile-time lemmas are decided by the compiler; the fixtures observe that
decision. Every negative has a positive sibling differing in one named respect,
a paired control (the mutation compiles when undone), and a reviewed primary
error code. The `.stderr` files are the reviewed baselines for the pinned
compiler.

| Fixture                                    | Kind | Sibling and single difference                                    | Observed diagnostic                                                             |
| ------------------------------------------ | ---- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `heterogeneous_service_storage`            | Pass | All three arms in one `Vec<Arc<dyn Resource>>`                   | Compiles                                                                        |
| `generic_only_native_port`                 | Pass | Arm G alone, no bridges                                          | Compiles                                                                        |
| `erased_only_port`                         | Pass | Arm E's best case, no native trait or bridge                     | Compiles                                                                        |
| `non_send_erased_port_future`              | Fail | `erased_only_port` minus `+ Send` on `PortFuture`                | `E0277`: `dyn Future<…>` cannot be sent, on `require_send`                      |
| `non_send_native_port_future`              | Fail | `generic_only_native_port` minus `+ Send` on `TaskQueries::view` | future cannot be sent between threads safely, in `TasksResource::get`           |
| `native_port_as_dyn`                       | Fail | `erased_only_port` naming `Arc<dyn TaskQueries>`                 | `E0038`: the trait `TaskQueries` is not dyn compatible                          |
| `rc_backed_service`                        | Fail | `generic_only_native_port` with `Rc` in the service              | `E0277`: `Rc<String>` can be neither shared nor sent, at the `TaskQueries` impl |
| `direct_erased_impl_conflicts_with_bridge` | Fail | `heterogeneous_service_storage` with a dual-port service         | `E0119`: conflicting `DynTaskQueries` implementations for `DualService`         |
| `missing_dependency_generic`               | Fail | Real arm G constructor without its annotations argument          | `E0061`                                                                         |
| `missing_dependency_erased`                | Fail | Real arm E constructor without its annotations argument          | `E0061`                                                                         |

_Table 2: Compile-time fixtures and the pinned compiler's reviewed diagnostics._

Paired controls: undoing each fail fixture's mutation yields trybuild's
"expected compile failure, but compiled successfully", recorded in the
transcripts below.

### Red and control transcripts

Each fail fixture was first compiled with its mutation present. `trybuild`
reported the primary error in Table 2 and wrote the reviewed `.stderr` baseline
under `TRYBUILD=overwrite`. The mutation was then undone in the working tree
and the same test re-run. `trybuild` reported `5 of 8 tests failed`: all five
fail fixtures compiled, so each baseline exists because of its named mutation
rather than an unrelated defect.

```plaintext
test pass/erased_only_port.rs [should pass] ... ok
test pass/generic_only_native_port.rs [should pass] ... ok
test pass/heterogeneous_service_storage.rs [should pass] ... ok
test fail/direct_erased_impl_conflicts_with_bridge.rs [should fail to compile] ...
Expected test case to fail to compile, but it succeeded.
test fail/native_port_as_dyn.rs [should fail to compile] ... mismatch
test fail/non_send_erased_port_future.rs [should fail to compile] ... error
Expected test case to fail to compile, but it succeeded.
test fail/non_send_native_port_future.rs [should fail to compile] ... mismatch
test fail/rc_backed_service.rs [should fail to compile] ... error
Expected test case to fail to compile, but it succeeded.
thread 'service_injection_contract_holds' panicked: 5 of 8 tests failed
```

The two `mismatch` rows compare the reviewed baseline with an empty actual
stderr, because the mutated code compiled; they are the same control result.

The two `missing_dependency_*` fixtures were added after this transcript. Their
mutation is an omitted constructor argument, so their control is the same call
with every argument supplied, which compiles in
`tests/support/service_injection/fixtures.rs` (`generic_resource` and
`erased_resource`) and in the arm registrations in
`tests/service_injection.rs`. The fixture differs from those compiling call
sites only by the omitted argument, and the reviewed baseline's first error
line is the arity error `E0061`. The final contract run executes all ten
fixtures and passes with the reviewed baselines. Their undo controls were run
separately and both reported
`Expected test case to fail to compile, but it succeeded` for the mutated
fixture, which is the paired-control result.

### Negative controls for the runtime witnesses

Each control was applied in the working tree, the named test was run, and the
change was reverted. The observed failure is quoted.

| Control                  | Mutation                                                       | Observed result                                                                                                                                                                                                       |
| ------------------------ | -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Coverage reach           | Remove `Just(CaseClass::Anonymous)` from the class strategy    | `generator_covers_every_class` fails: "class Anonymous must appear in at least 5% of samples, got 0"                                                                                                                  |
| Rejection order (policy) | `resource_policy()` returns `Policy::Public`                   | `rejections_never_reach_the_injected_port` fails: "case anonymous on arm G must be denied for a missing identity"                                                                                                     |
| Rejection order (port)   | Call the annotation port before `parse_task_path`              | The same test fails: "case malformed on arm G must not call the annotation port"                                                                                                                                      |
| Injection identity       | Construct arm G with a decoy counting port over the same store | `each_arm_answers_through_its_own_injected_service` fails on the recorded dependency/address                                                                                                                          |
| Property, arm E          | Arm E maps `NotFound` to 403                                   | `every_arm_matches_the_oracle` fails: arm 2 disagreed for `class=CrossTenant`, path `/tasks/1`                                                                                                                        |
| Task-port tenant rule    | Skip the task use case's tenant comparison only                | `task_port_is_tenant_scoped` fails directly: "another tenant must not obtain a view through the task port". The HTTP property alone would not see it because the annotation use case independently checks the tenant. |
| Property, tenant check   | Skip the tenant comparison in both use cases                   | The property fails: arm 0 disagreed for `class=CrossTenant`, path `/tasks/1`                                                                                                                                          |
| Property, path grammar   | Accept a leading zero in `parse_task_path`                     | The property fails: arm 0 disagreed for `class=Malformed`, path `/tasks/02`                                                                                                                                           |

_Table 9: Negative controls for the runtime witnesses._

## Dependency admission

E1 adds one crate: `insta = { version = "1.49.0", default-features = false }`
as a development dependency. It is admitted with a caret floor that compiles, a
licence inside the dependency baseline's allow-list, and default features off.
`insta` 1.49.0 was the newest release when the manifest changed; it is
Apache-2.0 with `rust-version` 1.66.0, and its only default feature enables
terminal colour output, which plain-text snapshots do not need. With
`default-features = false` it adds `insta` and `similar` to `Cargo.lock` and
reuses the locked `once_cell` and `tempfile`. Both licences are Apache-2.0. A
clean-environment `cargo fetch` added exactly those two packages (18 lines); no
shared package version changed.

E1 adds no `[features]` table, no optional dependency, no runtime dependency, no
`build.rs`, and no feature on an existing dependency, so it fits roadmap
1.2.1's decision D7. The 1.2.1 plan (PR #56) was still open when this ledger
was written; the facts above are recorded in its register's field names so that
plan can absorb them. Q-INSTA remains open only for 1.2.1's own contract test.

## Measurements

The counting rules are those in
[Pre-registered measures](#pre-registered-measures). The identifiers below are
the values at this candidate's history. Rebases rewrote the measurement commits
after the counts were taken, so Table 10 maps every earlier identifier to its
current equivalent; the specimen patches and counts are unchanged by the
rewrites. Files are counted under `examples/service_injection/`; sites are
distinct items (type definitions, impl blocks, free functions, constructor call
sites) in the same diffs; a forwarding function is an application-authored
pass-through on the responder-to-use-case path. Test and snapshot updates are
named where they accompany a commit but are outside the file measure. The
missing-dependency fixtures are an evidence commit, not an arm wiring commit.

| Role                   | Original  | First rebase | Current   |
| ---------------------- | --------- | ------------ | --------- |
| `S-driven/shared`      | `4925145` | `0d289ca`    | `368fa30` |
| `S-driving/shared` (1) | `71b7a87` | `64fda00`    | `dbeef8a` |
| `S-driving/G`          | `c53b03f` | `730d86a`    | `670acfe` |
| `S-driving/E`          | `38a8952` | `8c20305`    | `5a6a7f3` |
| `S-driving/H`          | `f32eadf` | `1974dab`    | `f817b35` |
| `S-driving/shared` (2) | `f055ecd` | `f9a42e0`    | `9180edb` |
| Fixture evidence       | `0f5e41b` | `e2775ae`    | `e17622a` |

_Table 10: Measurement commit identifiers across the rebases. The original
identifiers are historical; the current column is what the tables above use._

### `S-driven`

The scenario adds the driven clock port, makes `TaskService<R, C>`, and adds
`TaskView::as_of`. The whole change is shared: every arm uses the same service
type.

| Arm | Files changed | Sites changed | Forwarding functions | Diagnostic names dependency |
| --- | ------------- | ------------- | -------------------- | --------------------------- |
| G   | 0             | 0             | 0                    | not applicable              |
| H   | 0             | 0             | 0                    | not applicable              |
| E   | 0             | 0             | 0                    | not applicable              |

_Table 4: S-driven arm commits; the shared commit carries the scenario. The
per-arm zero rows mean that no arm-specific commit exists: the shared 7 files
and 17 sites apply to every arm equally and are not repeated in each row._

Shared commit `368fa30` (`S-driven/shared`): 7 files, 17 sites, 0 authored
forwarding functions. The arm commits are empty and the ledger records zero.
The missing-dependency diagnostic does not apply: no arm constructor gains a
clock argument, because the use case calls the driven port.

The driven clock never crosses the inbound adapter, so the four comparator
sketches add it only at the application-service declaration, its holder field,
its constructor, and the composition root. The counts below are structural
estimates from the role lists, not compiled builds.

| Comparator                        | Files changed | Role sites | Forwarding functions | Diagnostic names dependency | Detection           | Verdict      |
| --------------------------------- | ------------- | ---------- | -------------------- | --------------------------- | ------------------- | ------------ |
| (a) Actix application-wide façade | 2             | 4          | 0                    | not compiled (sketch)       | compile time        | not decisive |
| (b) Actix resource-local data     | 2             | 4          | 0                    | not compiled (sketch)       | compile time        | not decisive |
| (c) Falcon ASGI resource          | 2             | 5          | 0                    | not compiled (sketch)       | startup `TypeError` | not decisive |
| (d) Wildside state bundle         | 3             | 6          | 0                    | not compiled (sketch)       | compile time        | not decisive |

_Table 4b: S-driven comparator sketch. The scenario changes only the
application service, so no comparator's adapter wiring differs._

| Arm | Erasure artefacts | Resource type parameters | Primary error  | Diagnostic lines | Detection      | Façade |
| --- | ----------------- | ------------------------ | -------------- | ---------------- | -------------- | ------ |
| G   | none              | 0                        | not applicable | not applicable   | not applicable | no     |
| H   | none              | 0                        | not applicable | not applicable   | not applicable | no     |
| E   | none              | 0                        | not applicable | not applicable   | not applicable | no     |

_Table 4c: S-driven arm secondary measures. The clock is a native driven port
owned by the service; no arm changes its resource type or adds erasure._

| Comparator                        | Type parameters | Erasure artefacts | Primary error and diagnostic                | Diagnostic names dependency | Detection    | Façade or container          |
| --------------------------------- | --------------- | ----------------- | ------------------------------------------- | --------------------------- | ------------ | ---------------------------- |
| (a) Actix application-wide façade | not compiled    | not compiled      | not compiled                                | not compiled                | compile time | yes, application-wide façade |
| (b) Actix resource-local data     | not compiled    | not compiled      | not compiled                                | not compiled                | compile time | no                           |
| (c) Falcon ASGI resource          | not compiled    | not compiled      | not compiled; Python `TypeError` documented | not compiled                | startup      | no                           |
| (d) Wildside state bundle         | not compiled    | not compiled      | not compiled                                | not compiled                | compile time | yes, shared bundle           |

_Table 4d: S-driven comparator secondary measures. No comparator sketch is
compiled for this scenario, so diagnostic-dependent cells are marked rather
than estimated._

### `S-driving`

The scenario adds the driving annotation port. Shared commit `dbeef8a` declares
the ports, service, and store; the arm commits wire one storage shape each;
shared commit `9180edb` makes the count part of every arm's response.

| Commit    | Role     | Files changed | Sites changed | Forwarding functions | Diagnostic names dependency |
| --------- | -------- | ------------- | ------------- | -------------------- | --------------------------- |
| `dbeef8a` | Shared 1 | 5             | 12            | 0                    | not applicable              |
| `670acfe` | G        | 5             | 5             | 0                    | yes                         |
| `5a6a7f3` | E        | 4             | 7             | 0                    | yes                         |
| `f817b35` | H        | 2             | 2             | 0                    | yes (arm G's constructor)   |
| `9180edb` | Shared 2 | 3             | 3             | 0                    | not applicable              |

_Table 5: S-driving change surface by commit._

The G commit's five files include both annotation modules (removing the
temporary `dead_code` expectations staged with the shared commit) and
`application/mod.rs` (re-exporting `TaskAnnotations`). Both are staging
artefacts of adding a shared port before its first consumer, so its site count
excludes the removed attributes.

| Arm | Shared + arm files | Shared + arm sites | Forwarding functions | Diagnostic names dependency  |
| --- | ------------------ | ------------------ | -------------------- | ---------------------------- |
| G   | 8                  | 17                 | 0                    | yes                          |
| H   | 9                  | 22                 | 0                    | yes (shares G's constructor) |
| E   | 9                  | 19                 | 0                    | yes                          |

_Table 6: S-driving dependency-inclusive union per arm (both shared commits
plus every arm commit the arm depends on)._

The arm-level counts in Table 5 are the pre-registered attribution; Table 6 is
the comparison the decision rule uses, because it counts the files and sites a
reader following that arm would touch, including both shared commits.

Arm H is not buildable from its own commit alone. Its generic resource needs
the annotation parameter and `A: TaskAnnotations` bound introduced by arm G's
commit (3 sites in `generic_tasks.rs`), and its erased annotation field needs
`DynTaskAnnotations` and its forward bridge from arm E's commit (2 sites in
`erased_ports.rs`). Table 6 therefore reports 22 sites: 12 from the first
shared commit, 3 from the second, H's own 2, and those 5 dependency sites. An
earlier draft's 16 counted only the shared and H commits and was not a
standalone H change. The correction does not change the decision: the better
generic arm is G, whose 8 files and 17 sites remain no worse than arm E's 9 and
19 on every primary measure and strictly better on both.

### S-driving secondary measures

Reported for completeness; the decision rule does not use them. "Erasure
artefacts" counts the annotation-port additions only, because the task-port
bridge predates this scenario. Diagnostic lines use the operational rule (first
`error[` line to the next `error` line, here to end of file) in the reviewed
baselines.

| Arm | Erasure artefacts         | Type parameters | Primary error | Diagnostic lines | Detection | Façade or container |
| --- | ------------------------- | --------------- | ------------- | ---------------- | --------- | ------------------- |
| G   | none                      | 2 (`S`, `A`)    | `E0061`       | 23               | compile   | no                  |
| H   | 1 erased trait, 2 bridges | 2 (`S`, `A`)    | `E0061`       | 23               | compile   | no                  |
| E   | 1 erased trait, 1 bridge  | 0               | `E0061`       | 24               | compile   | no                  |

_Table 8: S-driving secondary measures per arm._

The operational diagnostic rule counts the text from the first `error[` line to
the next `error` line. The generic baseline's `E0061` block names
`TaskAnnotations` through the constructor's
`A: ?Sized + TaskAnnotations + 'static` bound; the erased baseline names
`DynTaskAnnotations` in the parameter type. Both arms therefore answer "yes" on
primary measure 4.

## Comparators

Role lists are declared before counting for each scenario.

| Role                   | Meaning                                                                                  |
| ---------------------- | ---------------------------------------------------------------------------------------- |
| Dependency declaration | The port or type the application adds.                                                   |
| Holder field           | The struct or state field that retains the dependency.                                   |
| Holder construction    | The constructor, builder, or registration call that accepts the dependency.              |
| Forwarding method      | An application-authored method that only calls another with the same semantic arguments. |
| Composition wiring     | The root that constructs the dependency and passes it on.                                |
| Handler signature      | The extraction or constructor parameter the inbound adapter names for the dependency.    |
| Call site              | The line that invokes the dependency from the adapter.                                   |

_Table 3: Roles counted for every arm and comparator._

### (a) Actix application-wide façade

Corbusier's shape: an `ApiState` holding `Arc<dyn …>` façades that forward to
services, injected once through `App::app_data`. This is the strong comparator
for application-wide wiring.

```rust
pub struct ApiState {
    pub tasks: Arc<dyn TaskApplication>,
    // One new field per dependency.
}

impl ApiState {
    pub fn new(tasks: Arc<dyn TaskApplication>) -> Self { Self { tasks } }
}

// One forwarding method per application operation.
#[async_trait]
impl TaskApplication for TaskService {
    async fn get_task(&self, ctx: &RequestContext, id: TaskId) -> Result<Task, TaskError> {
        self.get_by_id(ctx, id).await
    }
}

App::new().app_data(web::Data::new(ApiState::new(tasks)));
```

Roles touched when one dependency is added: declaration, holder field, holder
construction, forwarding method (one per operation), composition wiring, and
call site. The handler signature is `web::Data<ApiState>` and does not change.

Observed on Corbusier `19e1dafd…` (not normalized): `src/http_api/state.rs`
holds the struct, constructor, and every façade trait and impl;
`src/http_api/routes/tasks.rs` handlers extract `web::Data<ApiState>` and call
`state.tasks.<method>`. An equivalent port addition touches two files in the
API crate plus the composition root, and adds one forwarding method per
operation.

### (b) Actix resource-local data

`web::resource(…).app_data(Data::from(arc))` with `Data<dyn T>`
extraction.[^actix-data] This is the strong comparator for resource-local
injection, because Actix already permits every resource to hold its own
dependency.

```rust
App::new().service(
    web::resource("/tasks/{id}")
        .app_data(web::Data::from(tasks.clone()))
        .route(web::get().to(get_task)),
);

async fn get_task(state: web::Data<dyn TaskQueries>, path: web::Path<u64>)
    -> actix_web::Result<web::Json<TaskView>> { /* … */ }
```

Roles touched: declaration, holder construction (`app_data` per resource),
composition wiring, handler signature (`Data<dyn T>` per handler), and call
site. There is no shared holder field and no forwarding method.

No pinned consumer in the case study uses this shape; the role list is the
sketch above.

### (c) Falcon ASGI resource

A Falcon resource class with constructor injection, constructed in `create_app`
before `add_route`.[^falcon-asgi] The Falcon 4.4 ASGI tutorial constructs
`Images(config, store)` inside `create_app`; the WSGI tutorial shows that
omitting a constructor argument raises `TypeError` when the resource is
constructed at startup. The `TypeError` evidence is cited from the WSGI
tutorial, which demonstrates the same Python constructor rule; the ASGI
tutorial itself does not contain that example.[^falcon-wsgi]

```python
class TasksResource:
    def __init__(self, tasks: TaskQueries, annotations: TaskAnnotations) -> None:
        self._tasks = tasks
        self._annotations = annotations


def create_app() -> falcon.asgi.App:
    tasks = TaskService(store)
    annotations = AnnotationService(store)
    app = falcon.asgi.App()
    app.add_route("/tasks/{task_id}", TasksResource(tasks, annotations))
    return app
```

Roles touched: declaration, holder construction (constructor parameter and the
`create_app` call), composition wiring (`create_app`), handler signature
(constructor), and call site. There is no forwarding method.

Observed on Episodic `0740f26…` (not normalized): `episodic/api/app.py` defines
`ApiDependencies` and `create_app`, constructs every resource with its
dependencies, and calls `add_route`; `episodic/api/resources/base.py` stores
the unit-of-work factory in the resource constructor. An equivalent dependency
addition touches `ApiDependencies`, `create_app`, and each resource constructor
and `add_route` call that needs it.

### (d) Wildside state bundle

`HttpState` and `HttpStatePorts` package construction, and handlers read the
shared bundle. This is the comparator for a builder-based bundle.

```rust
pub struct HttpStatePorts {
    pub tasks: Arc<dyn TaskQueries>,
    // One new field per dependency.
}

pub struct HttpState {
    pub tasks: Arc<dyn TaskQueries>,
    // Every port is copied into the bundle.
}

impl HttpState {
    pub fn new(ports: HttpStatePorts) -> Self { Self { tasks: ports.tasks } }
    pub fn new_with_extra(ports: HttpStatePorts, extra: HttpStateExtraPorts) -> Self { /* … */ }
}
```

Roles touched: declaration, holder field (ports and state), holder construction
(both constructors and the builder), composition wiring, handler signature
(bundle extraction), and call site. There is no forwarding method.

Observed on Wildside `095178b…` (not normalized):
`backend/src/inbound/http/state.rs` defines `HttpStatePorts` (11 fields),
`HttpStateExtraPorts` (5 fields), and `HttpState` (16 fields), with `new` and
`new_with_extra` copying each field; `backend/src/server/state_builders.rs`
assembles the bundle. An equivalent port addition touches the ports struct, the
state struct, both constructors, the builder, and the composition root.

The comparator sketches are uncompiled documentation. Where pinned consumer
sources can be read, the observed files and sites are reported separately and
labelled "observed, not normalized".

Sources checked on 2026-12-03 are cited as footnotes.

[^actix-data]: Actix `web::Data`, actix-web 4.20.0 documentation,
    <https://docs.rs/actix-web/latest/actix_web/web/struct.Data.html>. It
    records the `Arc` wrapper, the `App`, `Scope`, and `Resource` registration
    points, `Data::from(Arc<dyn T>)`, and the 500 response for missing route
    data.

[^falcon-asgi]: Falcon ASGI tutorial, Falcon 4.4.0,
    <https://falcon.readthedocs.io/en/stable/user/tutorial-asgi.html>. It
    constructs `Images(config, store)` inside `create_app`.

[^falcon-wsgi]: Falcon WSGI tutorial, Falcon 4.4.0,
    <https://falcon.readthedocs.io/en/stable/user/tutorial.html>. It records
    the `TypeError` raised when a constructor argument is missing.

### Post-measurement contract repair (2026-12-03)

The measurements above are those of the tagged commits and are not rewritten.
After measurement, review found two contract defects in the specimen and both
were repaired before merge, without changing the retained decision:

- The driven read ports hid storage failure. `TaskRepository::find` returned
  `Option<Task>` and `AnnotationStore::count` returned `u32`, so an adapter
  outage would have been indistinguishable from absence or a zero count. Both
  now return `Result<_, StoreError>`, and the task and annotation use cases map
  an outage to a distinct `Unavailable` error that the HTTP adapter answers
  with 503 instead of 404 or a fabricated count.
- The annotation use case accepted a request context it never consulted.
  `AnnotationService` now takes the task repository and re-applies the same
  tenant rule as `TaskService`, so a non-HTTP caller cannot count annotations
  for another tenant's task by bypassing the resource.

The repair touches every arm symmetrically and does not alter the file or site
comparison recorded above; the arm table and decision remain as measured. The
plan owner authorized the 8,000-line code ceiling on 2026-12-11; the measured
5,657 net code lines are within it, and the ExecPlan records the spend and the
duplication-avoidance work.

## Decision

The pre-registered rule retains generic wiring when it is no worse than arm E
on every primary measure in both scenarios and strictly better on at least one.
`S-driven` ties at zero. In `S-driving`, generic wiring (the better of arms G
and H on each measure) is no worse on forwarding functions (both zero) and on
the diagnostic (both name the port trait), and it is strictly better once both
shared commits are included: 8 files and 17 sites against arm E's 9 and 19.

Interpretation of the rule. The sentence admits two readings: a strict
advantage in each scenario, or a strict advantage once across the scenarios.
`S-driven` is fully shared and cannot differentiate the arms, so the first
reading selects arm E and the second retains generic wiring. The plan owner
reviewed both readings on 2026-12-11 and accepted the across-scenarios reading,
which is the reading the decision above applies. The per-scenario reading is
recorded as the rejected alternative, so the ambiguity is settled for 2.1.2.

Generic resource wiring is therefore the documented default:
`TasksResource<S: ?Sized + TaskQueries, A: ?Sized + TaskAnnotations>`. Concrete
storage (arm G) avoids the additional boxed future for port dispatch and the
forward bridge; the service is still `Arc`-held and the responder future is
boxed by `async-trait` in every arm. The dyn instantiation (arm H) keeps the
substitution seam. Arm E remains permitted where an application needs an
object-safe, non-generic constructor, but it is not the default. No service
container, locator, universal context, or request-time lookup is involved.

## H1 verdict

The retained generic wiring changes 8 files and authors 0 forwarding functions.
The comparator role lists were fixed before counting; the pinned-source counts
are observed, not normalized.

| Comparator                        | Files changed | Roles touched (of seven) | Role sites (sketch) | Forwarding functions | Diagnostic names dependency | Missing-dependency detection | Verdict against the retained arm |
| --------------------------------- | ------------- | ------------------------ | ------------------- | -------------------- | --------------------------- | ---------------------------- | -------------------------------- |
| (a) Actix application-wide façade | 6             | 6                        | 6                   | 1 per operation      | not compiled (sketch)       | compile time                 | worse (more files)               |
| (b) Actix resource-local data     | 5             | 5                        | 5                   | 0                    | not compiled (sketch)       | 500 at request time          | worse (more files)               |
| (c) Falcon ASGI resource          | 5             | 5                        | 6                   | 0                    | not compiled (sketch)       | `TypeError` at startup       | worse (more files)               |
| (d) Wildside state bundle         | 6             | 6                        | 9                   | 0                    | not compiled (sketch)       | compile time                 | worse (more files)               |

_Table 7: Comparator verdicts against the retained generic arm. "Roles touched"
counts the pre-registered role list (Table 3) that the dependency addition
touches in each sketch; "Role sites" counts the concrete sites in those roles
(constructor and `create_app`/builder calls separately; the bundle's ports and
state fields separately). Both are structural estimates from the uncompiled
sketches, not normalized line measures. The verdict uses the pre-registered
file and forwarding measures._

| Comparator                        | Type parameters      | Erasure artefacts          | Primary error and diagnostic                | Detection        | Façade or container          |
| --------------------------------- | -------------------- | -------------------------- | ------------------------------------------- | ---------------- | ---------------------------- |
| (a) Actix application-wide façade | none on the resource | façade trait per operation | not compiled; no baseline                   | compile time     | yes, application-wide façade |
| (b) Actix resource-local data     | none                 | none                       | not compiled; no baseline                   | request-time 500 | no                           |
| (c) Falcon ASGI resource          | none                 | none                       | not compiled; Python `TypeError` documented | startup          | no                           |
| (d) Wildside state bundle         | none                 | none                       | not compiled; no baseline                   | compile time     | yes, shared bundle           |

_Table 7b: S-driving comparator secondary measures. The sketches are
uncompiled, so primary error codes and diagnostic line counts are marked not
compiled rather than invented._

H1 is revised. Resource-local injection removes the application-wide façade and
its per-operation forwarding method, and it detects a missing dependency at
compile time, no later than Actix's request-time 500 or Falcon's startup
`TypeError`. But when the dependency has its own port, service, and store, it
changes more files than every comparator: Actix's resource-local `Data` and
Falcon's constructor injection reach parity or better on files. Revised H1:
resource-local injection reduces forwarding layers and moves dependency errors
to compile time; it does not reduce the files changed for this dependency shape.

## Limits

- The specimen is one bounded application; it cannot establish that every
  consumer migrates without broader work.
- Dynamic dispatch and future allocation are accepted costs, per the terms of
  reference; static dispatch is not a benefit the project values on its own.
- No runtime-performance or code-size claim is made.
- The comparator sketches are uncompiled; they show wiring shape, not measured
  framework builds.

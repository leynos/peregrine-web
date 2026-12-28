# User Guide

This guide covers the repository's public build commands and the generated
Peregrine Web project after rendering it from the template. For contributor
gate details and the compiler and linker configuration, see the
[developers' guide](developers-guide.md).

## Build the Repository

Install Git, GNU Make, Bash, and rustup. The installer also needs `curl`,
`tar`, and `sha256sum` on native x86-64 GNU Linux to fetch and verify `mold`.
Install Clang on that host for the native build. From a checkout, install the
pinned build tools and check that the host is ready:

<!-- tested-example: install-build-tools -->
```sh
make install-build-tools
make check-build-tools
```

`make install-build-tools` installs the nightly and components pinned in
`rust-toolchain.toml`. On native x86-64 GNU Linux it also downloads the pinned
`mold` archive and verifies its checksum. That host needs Clang; other hosts
use their platform linker. `make coverage` additionally requires Clang and
`ld.lld`.

The repository's supported build Make targets are:

- `make build` — build the debug library.
- `make test` — run tests and doctests.
- `make lint` — run rustdoc, Clippy, and Whitaker checks.
- `make deny` — check every resolved package's licence, source, and ban policy.
- `make check-dependency-floors` — resolve each direct dependency at its caret
  floor and type-check every target there.
- `make typecheck` — check the code without building an executable.
- `make release` — build a production release artefact.
- `make package` — build and verify a Cargo package.
- `make coverage` — generate LCOV coverage data.
- `make all` — run formatting, lint, test, and spelling gates in sequence.

The supported baseline is the toolchain pinned in `rust-toolchain.toml` on a
native `x86_64-unknown-linux-gnu` host, with the committed `Cargo.lock`,
building every target with all features. This states what the gates verify
rather than a support commitment; `Cargo.toml` declares no `rust-version`.
`make deny` needs `cargo-deny` at the version in `tools/cargo-deny/VERSION`.
Install it under the configured build-tools prefix (`BUILD_TOOLS_PREFIX`,
default `~/.local`) with `cargo binstall`; when `cargo-binstall` is not
installed, use the pinned `cargo install` command instead:

<!-- tested-example: cargo-deny-binstall -->
```sh
cargo binstall --no-confirm --locked \
  --root "${BUILD_TOOLS_PREFIX:-$HOME/.local}" \
  "cargo-deny@$(cat tools/cargo-deny/VERSION)"
```

<!-- tested-example: cargo-deny-install -->
```sh
cargo install --locked \
  --root "${BUILD_TOOLS_PREFIX:-$HOME/.local}" \
  --version "=$(cat tools/cargo-deny/VERSION)" cargo-deny
```

`make check-dependency-floors` resolves against the live crates.io index and is
not a required check; `make check-fmt`, `make lint`, and `make test` pass on
the supported baseline. The [dependency baseline](dependency-baseline.md)
records the dated licence review and floor evidence, and the
[developers' guide](developers-guide.md#dependency-baseline) explains admission
and triage.

Cargo checks and tests default to `--all-targets --all-features`; set
`CARGO_FLAGS` or `TEST_FLAGS` to change those selections. `BUILD_JOBS` can
forward Cargo job options to builds and tests. Development routes preserve
exported `RUSTFLAGS` and add the repository's required flags. The release,
package, and coverage routes set their own compiler and linker options. Make
preflight rejects cross-target and unsupported linker or compiler overrides
before compilation.

Build, test, lint, and typecheck routes check their pinned prerequisites before
compiling. Coverage has its own preflight for its linker requirements. A
missing or mismatched pinned prerequisite, or an unsupported cross-target flag,
stops the relevant preflight with a `build-tools:` diagnostic. Messages for
missing tools include an installation hint where available. These Make targets
use the native host route; cross-target Make builds are unsupported. Detailed
flag behaviour, coverage setup, and CI checks are in the
[developers' guide](developers-guide.md).

## Generated Project Structure

Generated projects use Rust 2024 and include documented starter code. Library
projects render `src/lib.rs`. Application projects render `src/main.rs`,
`src/lib.rs`, release automation, and `[package.metadata.binstall]` metadata
for binary installation.

## Run the experimental resource-policy spike

Roadmap task 1.1.3 added a specimen under `peregrine_web::spike` to test
resource-owned policy, admission ordering, erased request bodies, and
cancellation. It is **not** a usable framework: there is no router, server,
authentication, or authorization provider, and the exported names carry no
stability promise. Use it to inspect the evidence, not to build an application.

The specimen is exercised by the integration tests and by a runnable example
that builds one public and one protected resource with injected dependencies,
checks each outcome programmatically, and exits zero when the observations hold:

<!-- tested-example: resource-policy-spike-example -->
```sh
cargo run --example resource_policy_spike
```

The example prints nothing on success and returns a diagnostic error when an
expected outcome is missing. The
[spike evidence ledger](resource-policy-ownership-spike.md) records what each
witness establishes and what the experiment does not prove.

The specimen freezes a resource's method and policy when you register it.
Registration fails with a typed error when a protected policy has no enforcer
configured. At invocation, a protected registration refuses a request that
carries no identity before the enforcer runs, an enforcer denial withholds the
request from the responder, and a public registration never consults the
enforcer. Only `GET` reaches a responder; any other frozen method is refused
with the method it names, and a request whose method differs from the
registration reports both methods. Every outcome is returned as a typed value
rather than a status code.

## Run the service-injection experiment

Roadmap task 1.3.1 added a specimen under `examples/service_injection/` that
compares three ways a resource can own an application service: a concrete
service behind a generic resource, the same generic resource over an
application-owned erased port, and a non-generic resource holding
`Arc<dyn Port>`. It is an experiment, not a framework API, and its names carry
no stability promise.

The example builds one store and all three arms, invokes permitted,
cross-tenant, missing, malformed, badly identified, and anonymous requests
against every arm, and exits zero only when the arms agree:

<!-- tested-example: service-injection-example -->
```sh
cargo run --example service_injection
```

The example prints nothing on success. The
[experiment ledger](service-injection-experiment.md) records the measured
change surface, the comparator verdicts, and the retained boundary, and
[ADR 009](adrs/adr-0009-resource-service-storage.md) records the decision.
Generic resource wiring is the default; a non-generic erased resource remains
available where an application needs an object-safe constructor.

## Review the proposed Mornington contracts

Peregrine currently exports scaffolding, not a runnable HTTP framework. The
owner selected a Mornington reimplementation as its proving ground: HTTP/1.1
behind Traefik, explicit trusted proxy peers, JSON long polling, and no
upgrades. HTTP/2 and native TLS are deferred. No API below can be invoked yet.

The [technical design](peregrine-design.md) is the canonical proposed contract:
§6 distinguishes ordinary completion from cancellation, §7.2 chooses the
winning failure, §5.1 applies HEAD and no-content rules, and §9.2 lists the
proving-ground configuration. On ordinary completion, every response hook runs
once in reverse order, including hooks without forward setup. A hook failure
selects sanitized 500 while remaining hooks continue. Dropping a future, panic,
disconnect, or deadline cancellation does not promise the remaining hooks.

Before response handoff a supervised execution deadline can produce minimal
504; after handoff, body failure terminates transfer without replacing status.
A successful application mutation can therefore coexist with HTTP/transfer
failure. Response hooks are not rollback or guaranteed cleanup. Mornington's
application owns authorization, durable storage, and effect recovery.

The approved proving-ground 30-second deadline allows the pilot's 25-second
long poll. Byte, idle, connection, transfer, and drain limits have separate
scopes. Socket/parser limits do not apply to in-process execution;
engine/body-owner limits do. Request-body ingestion has a total-byte cap unless
the named request-stream opt-out is selected. Response streams have no
cumulative byte cap. Both retain finite idle deadlines and admission
accounting; transferring request ingestion into a response does not remove its
input policy. CFG01–CFG33 were approved on 2026-10-17 for the proving ground
only. They must all be revisited after the exercise using reproducible evidence
before 1.0 parameter acceptance; their approval establishes no measured
release-capacity guarantee. See
[ToR §9.1](terms-of-reference.md#91-mornington-pilot-and-comparative-review)
for the pinned Actix-design comparator and acceptance scope.

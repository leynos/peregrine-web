# Dependency baseline

This document is the living record of Peregrine Web's dependency and feature
baseline. [ADR 008](adrs/adr-0008-dependency-and-licence-baseline.md) records
the policy; the admission procedure and the operational runbooks are in the
[developers' guide](developers-guide.md#dependency-baseline).

Recorded: 2026-12-25, against `Cargo.lock` at revision `174dec6`, which
resolves 231 packages: the root `peregrine-web` package and 230 dependencies.

## Purpose and scope

The baseline covers every direct dependency declared in `Cargo.toml` and every
package that graph resolves, on every platform and including development
dependencies. It is re-checked mechanically in three places:

- `make test` runs the `tests/dependency_baseline.rs` contract. It fails,
  naming the table, crate, and rule, when a direct declaration is not a single
  full caret comparator, uses an unreviewed form or table, lacks a matching
  record, or the crate gains a feature surface.
- `make deny` evaluates `deny.toml` over the whole resolved graph, rejecting
  any licence outside the allow-list, any source outside crates.io, and
  wildcard requirements.
- `make check-dependency-floors` resolves each direct dependency at exactly
  its caret floor in a scratch copy of the worktree and type-checks every
  target and feature there.

The baseline does not select the framework's future HTTP stack. `matchit`,
`tracing`, `metrics`, and runtime `serde` remain candidate families that no
slice has selected; each later addition follows the admission procedure.

## Supported baseline

The supported baseline is the toolchain pinned in `rust-toolchain.toml` (channel
`nightly-2026-11-06`, `rustc` 1.101.0-nightly, commit `249c1e4e3`) on a native
`x86_64-unknown-linux-gnu` host, with the committed `Cargo.lock`, building
every target with all features. This states what the repository's gates verify;
it is not a support commitment and does not answer terms of reference Q5.
`Cargo.toml` declares no `rust-version`.

At this revision:

- `cargo` is 1.101.0-nightly, commit `3c747ea3e`; the pinned components are
  `clippy`, `llvm-tools-preview`, `rustc-codegen-cranelift-preview`,
  `rust-analyzer`, `rust-src`, and `rustfmt`.
- The development profile uses the LLVM backend. The Cranelift selection in
  `.cargo/config.toml` is commented out under the estate decision recorded
  there, with review due 14 May 2027.
- `.cargo/config.toml` sets `[build] rustflags = ["-Zthreads=8"]`; the native
  x86_64 GNU Linux target selects the repository's Clang wrapper and
  `-fuse-ld=mold`, with the pinned `mold` 2.41.0 and the same parallel-frontend
  flag.
- `make check-fmt`, `make lint`, `make test`, `make deny`, and
  `make check-dependency-floors` pass on this baseline.

## Where the register lives

Every direct dependency carries a record beside its declaration under
`[package.metadata.dependency-baseline.<table>.<crate>]` in `Cargo.toml`, where
`<table>` is `dependencies`, `dev-dependencies`, or `build-dependencies`. A
record has:

- `purpose`, why the crate is needed;
- `used-by`, the repository paths that use it, each of which must exist; and
- `feature-rationale`, present exactly when the declaration carries a
  `features` key (even an empty `features = []`) or sets
  `default-features = false`.

View the register as Cargo sees it:

```sh
cargo metadata --no-deps --format-version 1
```

The contract reads the same metadata. Cargo ignores `package.metadata`, so
records add nothing to the built crate. The register has 25 records: 6 runtime
dependencies and 19 development dependencies.

## Licence review

Reviewed 2026-12-25 against the 231 resolved packages in the committed
`Cargo.lock`, with `cargo-deny` 0.20.2 (the version pinned in
`tools/cargo-deny/VERSION`) and `deny.toml`. The gate is `make deny`:

```plaintext
cargo fetch --locked
cargo deny --offline --locked check licenses bans sources
warning[no-license-field]: license expression was not specified in manifest for crate 'mockable = 3.0.0'
 ├ mockable v3.0.0
   └── (dev) peregrine-web v0.1.0

bans ok, licenses ok, sources ok
```

`deny.toml` pre-approves a permissive, ISC-compatible set: `0BSD`, `Apache-2.0`,
`Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `BSL-1.0`,
`CC0-1.0`, `ISC`, `MIT`, `MIT-0`, `Unicode-3.0`, `Unicode-DFS-2016`, and
`Zlib`. Copyleft identifiers, non-OSI identifiers, and unknown licences stay
denied. The check covers development dependencies (`include-dev = true`) and
every platform (`[graph] all-features = true`, with no target restriction). It
denies wildcard requirements and unknown registries or Git sources, and reports
duplicate versions as warnings. Advisories are deliberately not enabled here:
they stay with `make audit`. Five allowed identifiers are not encountered in
the present graph, which `unused-allowed-license = "allow"` permits: `0BSD`,
`BSL-1.0`, `CC0-1.0`, `MIT-0`, and `Unicode-DFS-2016`.

The listing below is the output of
`cargo deny --offline --locked list --layout license` with `deny.toml` present,
wrapped at 118 columns without changing entries or their order. It covers 230
packages. The 231st, `zerocopy-derive` 0.8.62, is filtered by `cargo-deny` from
the checked graph because its only edge from `zerocopy` is the inactive
`cfg(any())` target; its declared expression,
`BSD-2-Clause OR Apache-2.0 OR MIT`, allows every branch.

```plaintext
Apache-2.0 (166): allocator-api2@0.2.21, ambient-authority@0.0.2, annotate-snippets@0.12.18, anstyle@1.0.15,
    arc-swap@1.9.3, arraydeque@0.5.1, async-trait@0.1.92, atomic-waker@1.1.2, autocfg@1.5.1, base64@0.23.1,
    basic-toml@0.1.10, bitflags@2.13.2, block-buffer@0.12.1, camino@1.2.6, cap-primitives@4.0.3, cap-std@4.0.3,
    cargo-platform@0.3.3, cfg-if@1.0.5, const-oid@0.10.2, core_detect@1.0.0, cpufeatures@0.3.1, crypto-common@0.2.2,
    ctor@1.0.13, diff@0.1.13, digest@0.11.3, displaydoc@0.2.7, encoding_rs@0.8.44, encoding_rs_io@0.1.8,
    equivalent@1.0.2, errno@0.3.14, fastrand@2.5.0, find-crate@0.6.3, fluent@0.17.0, fluent-bundle@0.16.0,
    fluent-langneg@0.13.1, fluent-syntax@0.12.0, fs-set-times@0.20.3, futures-core@0.3.34, getrandom@0.3.4,
    getrandom@0.4.3, gherkin@0.16.0, glob@0.3.4, googletest@0.14.4, googletest_macro@0.14.4, granit-parser@3.0.1,
    hashbrown@0.17.1, heck@0.5.0, http@1.5.0, httparse@1.10.1, httpdate@1.0.3, hybrid-array@0.4.15, indexmap@2.14.2,
    insta@1.49.0, intl-memoizer@0.5.3, intl_pluralrules@7.0.2, inventory@0.3.25, io-extras@0.19.0, io-lifetimes@2.0.4,
    io-lifetimes@3.0.1, ipnet@2.12.2, itoa@1.0.18, libc@0.2.189, link-section@0.19.3, linktime-proc-macro@0.2.3,
    linux-raw-sys@0.12.1, lock_api@0.4.14, log@0.4.35, maybe-owned@0.3.4, mime@0.3.17, multiversion_no_op@1.0.0,
    newt-hype@0.2.0, nohash-hasher@0.2.0, num-traits@0.2.19, once_cell@1.21.4, parking_lot@0.12.5,
    parking_lot_core@0.9.12, pin-project-lite@0.2.17, ppv-lite86@0.2.21, pretty_assertions@1.4.1,
    proc-macro-crate@3.5.0, proc-macro-error-attr3@3.1.1, proc-macro-error3@3.1.1, proc-macro-hack@0.5.20+deprecated,
    proc-macro2@1.0.107, proptest@1.11.0, quote@1.0.47, r-efi@5.3.0, r-efi@6.0.0, rand@0.9.5, rand_chacha@0.9.0,
    rand_core@0.9.5, rand_xorshift@0.4.0, regex@1.13.1, regex-automata@0.4.18, regex-syntax@0.8.11,
    relative-path@1.9.3, rstest@0.27.0, rstest_macros@0.27.0, rustc-hash@2.1.3, rustc_version@0.4.1, rustix@1.1.5,
    rustix-linux-procfs@0.1.1, rustversion@1.0.23, scopeguard@1.2.0, self_cell@1.3.0, semver@1.0.28, serde@1.0.229,
    serde-saphyr@3.0.0, serde_core@1.0.229, serde_derive@1.0.229, serde_json@1.0.157, serde_spanned@1.1.1,
    sha2@0.11.1, simdutf8@0.1.5, similar@2.7.0, smallvec@1.16.4, socket2@0.6.5, stable_deref_trait@1.2.1, syn@2.0.119,
    syn@3.0.6, sys-locale@0.3.2, target-tuple@1.0.2, tempfile@3.27.0, thiserror@1.0.69, thiserror@2.0.21,
    thiserror-impl@1.0.69, thiserror-impl@2.0.21, toml@0.5.11, toml@1.1.6+spec-1.1.0, toml_datetime@1.1.1+spec-1.1.0,
    toml_edit@0.25.15+spec-1.1.0, toml_parser@1.1.3+spec-1.1.0, toml_writer@1.1.2+spec-1.1.0, trybuild@1.0.122,
    type-map@0.5.1, typed-builder@0.23.2, typed-builder-macro@0.23.2, typenum@1.20.1, unarray@0.1.4,
    unic-langid@0.9.6, unic-langid-impl@0.9.6, unic-langid-macros@0.9.6, unic-langid-macros-impl@0.9.6,
    unicase@2.10.0, unicode-ident@1.0.26, unicode-segmentation@1.13.3, unicode-width@0.2.3, utf8_iter@1.1.0,
    utf_types@1.0.0, wasi@0.11.1+wasi-snapshot-preview1, wasip2@1.0.4+wasi-0.2.12, windows-link@0.2.1,
    windows-sys@0.59.0, windows-sys@0.61.2, windows-targets@0.52.6, windows_aarch64_gnullvm@0.52.6,
    windows_aarch64_msvc@0.52.6, windows_i686_gnu@0.52.6, windows_i686_gnullvm@0.52.6, windows_i686_msvc@0.52.6,
    windows_x86_64_gnu@0.52.6, windows_x86_64_gnullvm@0.52.6, windows_x86_64_msvc@0.52.6, wit-bindgen@0.57.1,
    yansi@1.0.1, zerocopy@0.8.62
Apache-2.0 WITH LLVM-exception (14): ambient-authority@0.0.2, cap-primitives@4.0.3, cap-std@4.0.3,
    fs-set-times@0.20.3, io-extras@0.19.0, io-lifetimes@2.0.4, io-lifetimes@3.0.1, linux-raw-sys@0.12.1, rustix@1.1.5,
    rustix-linux-procfs@0.1.1, wasi@0.11.1+wasi-snapshot-preview1, wasip2@1.0.4+wasi-0.2.12, winx@0.36.4,
    wit-bindgen@0.57.1
BSD-2-Clause (1): zerocopy@0.8.62
BSD-3-Clause (1): encoding_rs@0.8.44
GPL-2.0-only (1): self_cell@1.3.0
ISC (6): peregrine-web@0.1.0, rstest-bdd@0.6.0, rstest-bdd-harness@0.6.0, rstest-bdd-macros@0.6.0,
    rstest-bdd-patterns@0.6.0, rstest-bdd-policy@0.6.0
LGPL-2.1-or-later (2): r-efi@5.3.0, r-efi@6.0.0
MIT (199): aho-corasick@1.1.5, allocator-api2@0.2.21, ambient-authority@0.0.2, annotate-snippets@0.12.18,
    anstyle@1.0.15, arc-swap@1.9.3, arraydeque@0.5.1, async-trait@0.1.92, atomic-waker@1.1.2, autocfg@1.5.1,
    base64@0.23.1, basic-toml@0.1.10, bitflags@2.13.2, block-buffer@0.12.1, bytes@1.12.1, camino@1.2.6,
    cap-primitives@4.0.3, cap-std@4.0.3, cargo-platform@0.3.3, cargo_metadata@0.23.1, cfg-if@1.0.5, const-oid@0.10.2,
    convert_case@0.12.0, core_detect@1.0.0, cpufeatures@0.3.1, crypto-common@0.2.2, ctor@1.0.13, derive_more@2.1.1,
    derive_more-impl@2.1.1, diff@0.1.13, digest@0.11.3, displaydoc@0.2.7, encoding_rs@0.8.44, encoding_rs_io@0.1.8,
    equivalent@1.0.2, errno@0.3.14, fastrand@2.5.0, find-crate@0.6.3, fluent@0.17.0, fluent-bundle@0.16.0,
    fluent-langneg@0.13.1, fluent-syntax@0.12.0, fs-set-times@0.20.3, futures-core@0.3.34, getrandom@0.3.4,
    getrandom@0.4.3, gherkin@0.16.0, glob@0.3.4, granit-parser@3.0.1, hashbrown@0.17.1, heck@0.5.0, http@1.5.0,
    http-body@1.1.0, http-body-util@0.1.5, httparse@1.10.1, httpdate@1.0.3, hybrid-array@0.4.15, hyper@1.12.0,
    hyper-util@0.1.21, i18n-config@0.4.8, i18n-embed@0.16.0, i18n-embed-impl@0.8.4, indexmap@2.14.2,
    intl-memoizer@0.5.3, intl_pluralrules@7.0.2, inventory@0.3.25, io-extras@0.19.0, io-lifetimes@2.0.4,
    io-lifetimes@3.0.1, ipnet@2.12.2, itoa@1.0.18, libc@0.2.189, link-section@0.19.3, linktime-proc-macro@0.2.3,
    linux-raw-sys@0.12.1, lock_api@0.4.14, log@0.4.35, maybe-owned@0.3.4, memchr@2.8.3, mime@0.3.17, mime_guess@2.0.5,
    mio@1.2.4, mockable@3.0.0, multiversion_no_op@1.0.0, newt-hype@0.2.0, nohash-hasher@0.2.0, num-traits@0.2.19,
    once_cell@1.21.4, parking_lot@0.12.5, parking_lot_core@0.9.12, peg@0.6.3, peg-macros@0.6.3, peg-runtime@0.6.3,
    pin-project-lite@0.2.17, ppv-lite86@0.2.21, pretty_assertions@1.4.1, proc-macro-crate@3.5.0,
    proc-macro-error-attr3@3.1.1, proc-macro-error3@3.1.1, proc-macro-hack@0.5.20+deprecated, proc-macro2@1.0.107,
    proptest@1.11.0, quote@1.0.47, r-efi@5.3.0, r-efi@6.0.0, rand@0.9.5, rand_chacha@0.9.0, rand_core@0.9.5,
    rand_xorshift@0.4.0, redox_syscall@0.5.18, regex@1.13.1, regex-automata@0.4.18, regex-syntax@0.8.11,
    relative-path@1.9.3, rstest@0.27.0, rstest_macros@0.27.0, rust-embed@8.13.0, rust-embed-impl@8.13.0,
    rust-embed-utils@8.13.0, rustc-hash@2.1.3, rustc_version@0.4.1, rustix@1.1.5, rustix-linux-procfs@0.1.1,
    rustversion@1.0.23, same-file@1.0.6, scopeguard@1.2.0, semver@1.0.28, serde@1.0.229, serde-saphyr@3.0.0,
    serde_core@1.0.229, serde_derive@1.0.229, serde_json@1.0.157, serde_spanned@1.1.1, sha2@0.11.1, simdutf8@0.1.5,
    smallvec@1.16.4, smawk@0.3.3, socket2@0.6.5, stable_deref_trait@1.2.1, syn@2.0.119, syn@3.0.6,
    synstructure@0.14.0, sys-locale@0.3.2, target-tuple@1.0.2, tempfile@3.27.0, termcolor@1.4.1, textwrap@0.16.4,
    thiserror@1.0.69, thiserror@2.0.21, thiserror-impl@1.0.69, thiserror-impl@2.0.21, tokio@1.54.1,
    tokio-macros@2.7.2, toml@0.5.11, toml@1.1.6+spec-1.1.0, toml_datetime@1.1.1+spec-1.1.0,
    toml_edit@0.25.15+spec-1.1.0, toml_parser@1.1.3+spec-1.1.0, toml_writer@1.1.2+spec-1.1.0, tracing@0.1.44,
    tracing-attributes@0.1.31, tracing-core@0.1.36, trybuild@1.0.122, type-map@0.5.1, typed-builder@0.23.2,
    typed-builder-macro@0.23.2, typenum@1.20.1, unarray@0.1.4, unic-langid@0.9.6, unic-langid-impl@0.9.6,
    unic-langid-macros@0.9.6, unic-langid-macros-impl@0.9.6, unicase@2.10.0, unicode-ident@1.0.26,
    unicode-segmentation@1.13.3, unicode-width@0.2.3, utf8_iter@1.1.0, utf_types@1.0.0, walkdir@2.5.0,
    wasi@0.11.1+wasi-snapshot-preview1, wasip2@1.0.4+wasi-0.2.12, winapi-util@0.1.11, windows-link@0.2.1,
    windows-sys@0.59.0, windows-sys@0.61.2, windows-targets@0.52.6, windows_aarch64_gnullvm@0.52.6,
    windows_aarch64_msvc@0.52.6, windows_i686_gnu@0.52.6, windows_i686_gnullvm@0.52.6, windows_i686_msvc@0.52.6,
    windows_x86_64_gnu@0.52.6, windows_x86_64_gnullvm@0.52.6, windows_x86_64_msvc@0.52.6, winnow@1.0.4,
    wit-bindgen@0.57.1, yansi@1.0.1, zerocopy@0.8.62, zmij@1.0.23
Unicode-3.0 (19): icu_collections@2.4.0, icu_locale_core@2.4.0, icu_locale_fallback@2.4.0,
    icu_locale_fallback_data@2.4.0, icu_provider@2.4.0, icu_segmenter@2.4.0, icu_segmenter_data@2.4.0, litemap@0.8.3,
    potential_utf@0.1.6, tinystr@0.8.5, unicode-ident@1.0.26, writeable@0.6.4, yoke@0.8.4, yoke-derive@0.8.4,
    zerofrom@0.1.8, zerofrom-derive@0.1.8, zerotrie@0.2.5, zerovec@0.11.9, zerovec-derive@0.11.7
Unlicense (6): aho-corasick@1.1.5, memchr@2.8.3, same-file@1.0.6, termcolor@1.4.1, walkdir@2.5.0, winapi-util@0.1.11
Zlib (1): foldhash@0.2.0
```

`list --layout license` decomposes each SPDX expression into identifiers, so it
lists `GPL-2.0-only`, `LGPL-2.1-or-later`, and `Unlicense` even though no
package requires one of them alone. Every such package offers an allowed branch:
`self_cell` offers `Apache-2.0`, both `r-efi` versions offer `MIT` or
`Apache-2.0`, and the six `Unlicense` packages offer `MIT`. The expression
counts over all 231 packages are:

| Declared licence expression                           | Packages |
| ----------------------------------------------------- | -------- |
| `MIT OR Apache-2.0`                                   | 117      |
| `MIT`                                                 | 31       |
| `Apache-2.0 OR MIT`                                   | 21       |
| `Unicode-3.0`                                         | 18       |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 13       |
| `ISC`                                                 | 6        |
| `Apache-2.0`                                          | 4        |
| `MIT/Apache-2.0`                                      | 4        |
| `Unlicense OR MIT`                                    | 4        |
| `BSD-2-Clause OR Apache-2.0 OR MIT`                   | 2        |
| `MIT OR Apache-2.0 OR LGPL-2.1-or-later`              | 2        |
| `Unlicense/MIT`                                       | 2        |
| no `license` field; `LICENSE` file detected as `MIT`  | 1        |
| `(Apache-2.0 OR MIT) AND BSD-3-Clause`                | 1        |
| `(MIT OR Apache-2.0) AND Unicode-3.0`                 | 1        |
| `Apache-2.0 OR GPL-2.0-only`                          | 1        |
| `Apache-2.0 WITH LLVM-exception`                      | 1        |
| `Apache-2.0/MIT`                                      | 1        |
| `Zlib`                                                | 1        |

Points recorded from the review:

- `mockable` 3.0.0 declares no `license` field; `cargo-deny` retrieves `MIT`
  from its `LICENSE` file (`files-expr = "MIT"`), and the detection passes even
  when `confidence-threshold` is raised from the configured 0.93 to 1.0. No
  exception entry is needed.
- `encoding_rs` 0.8.44 declares `(Apache-2.0 OR MIT) AND BSD-3-Clause`; both
  conjuncts are allowed because `BSD-3-Clause` is on the allow-list.
- `insta` 1.49.0 and `similar` 2.7.0, added for snapshots, declare
  `Apache-2.0`. `semver` 1.0.28 declares `MIT OR Apache-2.0`.
- Duplicate crate names are `getrandom`, `io-lifetimes`, `r-efi`, `syn`,
  `thiserror`, `thiserror-impl`, `toml`, and `windows-sys`. All are transitive;
  `cargo-deny` warns rather than denying them.
- The non-SPDX deprecated spellings `MIT/Apache-2.0`, `Apache-2.0/MIT`, and
  `Unlicense/MIT` are accepted by `cargo-deny`; each alternative is allowed.

## Caret floors

Every direct requirement is a single full caret comparator
(`^major.minor.patch` or the equivalent bare `major.minor.patch`) with no
pre-release. A floor is honest when resolving the direct dependency at exactly
that version type-checks every target and feature.
`make check-dependency-floors` copies the tracked and untracked-but-not-ignored
files present in the worktree into `target/dependency-floors/tree/` (excluding
`.cargo/`, and skipping a tracked path deleted without staging), refuses to run
when Cargo's effective `net.offline` is enabled as queried from the scratch
tree (so a nearer configuration under `target/` is included), resolves with
`cargo generate-lockfile -Zdirect-minimal-versions` against the live crates.io
index, prints one `dependency-floors: <table> <crate> <version>` line for each
verified floor, fails if any direct dependency resolves above its floor, and
type-checks with `--all-targets --all-features --locked`:

```plaintext
$ make check-dependency-floors
build-tools: mold 2.41.0 at /home/leynos/.local/bin/ld.mold
build-tools: toolchain nightly-2026-11-06 and selected components available
build.rustflags = ["-Zthreads=8"]
dependency-floors: resolving direct dependencies at their declared floors
    Updating crates.io index
     Locking 221 packages
      Adding bytes v1.12.1 (available: v1.12.2)
      Adding camino v1.2.0 (available: v1.2.6)
      Adding googletest v0.14.4 (available: v0.15.0)
      Adding http v1.5.0 (available: v1.6.0)
      Adding hyper v1.12.0 (available: v1.13.1)
      Adding hyper-util v0.1.21 (available: v0.1.22)
      Adding proptest v1.9.0 (available: v1.12.0)
      Adding rstest v0.27.0 (available: v0.29.1)
      Adding rstest-bdd v0.6.0 (available: v0.6.1)
      Adding rstest-bdd-macros v0.6.0 (available: v0.6.1)
      Adding serde v1.0.228 (available: v1.0.230)
      Adding serde-saphyr v3.0.0 (available: v3.1.0)
      Adding serde_core v1.0.228 (available: v1.0.230)
      Adding serde_derive v1.0.228 (available: v1.0.230)
      Adding serde_json v1.0.154 (available: v1.0.157)
      Adding thiserror v2.0.21 (available: v2.0.24)
      Adding thiserror-impl v2.0.21 (available: v2.0.24)
      Adding tokio v1.54.1 (available: v1.55.0)
      Adding toml v1.1.3+spec-1.1.0 (available: v1.2.3+spec-1.1.0)
      Adding trybuild v1.0.122 (available: v1.0.128)
dependency-floors: dependencies async-trait 0.1.92
dependency-floors: dependencies bytes 1.12.1
dependency-floors: dependencies http 1.5.0
dependency-floors: dependencies http-body 1.1.0
dependency-floors: dependencies http-body-util 0.1.5
dependency-floors: dependencies thiserror 2.0.21
dependency-floors: dev-dependencies camino 1.2.0
dependency-floors: dev-dependencies cap-std 4.0.3
dependency-floors: dev-dependencies googletest 0.14.4
dependency-floors: dev-dependencies hyper 1.12.0
dependency-floors: dev-dependencies hyper-util 0.1.21
dependency-floors: dev-dependencies insta 1.49.0
dependency-floors: dev-dependencies mockable 3.0.0
dependency-floors: dev-dependencies pretty_assertions 1.4.1
dependency-floors: dev-dependencies proptest 1.9.0
dependency-floors: dev-dependencies rstest 0.27.0
dependency-floors: dev-dependencies rstest-bdd 0.6.0
dependency-floors: dev-dependencies rstest-bdd-macros 0.6.0
dependency-floors: dev-dependencies semver 1.0.28
dependency-floors: dev-dependencies serde 1.0.228
dependency-floors: dev-dependencies serde-saphyr 3.0.0
dependency-floors: dev-dependencies serde_json 1.0.154
dependency-floors: dev-dependencies tokio 1.54.1
dependency-floors: dev-dependencies toml 1.1.3+spec-1.1.0
dependency-floors: dev-dependencies trybuild 1.0.122
dependency-floors: type-checking every target and feature at the floors
    Finished `dev` profile [unoptimized] target(s) in 1m 33s
dependency-floors: every direct dependency type-checks at its declared floor
```

Every floor resolved and type-checked; no floor was raised. Each direct
dependency's floor, its resolution in the minimal-version tree, and its
resolution in the committed lockfile:

| Table   | Crate               | Requirement | At floor         | `Cargo.lock`     |
| ------- | ------------------- | ----------- | ---------------- | ---------------- |
| runtime | `async-trait`       | `^0.1.92`   | 0.1.92           | 0.1.92           |
| runtime | `bytes`             | `^1.12.1`   | 1.12.1           | 1.12.1           |
| runtime | `http`              | `^1.5.0`    | 1.5.0            | 1.5.0            |
| runtime | `http-body`         | `^1.1.0`    | 1.1.0            | 1.1.0            |
| runtime | `http-body-util`    | `^0.1.5`    | 0.1.5            | 0.1.5            |
| runtime | `thiserror`         | `^2.0.21`   | 2.0.21           | 2.0.21           |
| dev     | `camino`            | `^1.2.0`    | 1.2.0            | 1.2.6            |
| dev     | `cap-std`           | `^4.0.3`    | 4.0.3            | 4.0.3            |
| dev     | `googletest`        | `^0.14.4`   | 0.14.4           | 0.14.4           |
| dev     | `hyper`             | `^1.12.0`   | 1.12.0           | 1.12.0           |
| dev     | `hyper-util`        | `^0.1.21`   | 0.1.21           | 0.1.21           |
| dev     | `insta`             | `^1.49.0`   | 1.49.0           | 1.49.0           |
| dev     | `mockable`          | `^3.0.0`    | 3.0.0            | 3.0.0            |
| dev     | `pretty_assertions` | `^1.4.1`    | 1.4.1            | 1.4.1            |
| dev     | `proptest`          | `^1.9.0`    | 1.9.0            | 1.11.0           |
| dev     | `rstest`            | `^0.27.0`   | 0.27.0           | 0.27.0           |
| dev     | `rstest-bdd`        | `^0.6.0`    | 0.6.0            | 0.6.0            |
| dev     | `rstest-bdd-macros` | `^0.6.0`    | 0.6.0            | 0.6.0            |
| dev     | `semver`            | `^1.0.28`   | 1.0.28           | 1.0.28           |
| dev     | `serde`             | `^1.0.228`  | 1.0.228          | 1.0.229          |
| dev     | `serde-saphyr`      | `^3.0.0`    | 3.0.0            | 3.0.0            |
| dev     | `serde_json`        | `^1.0.154`  | 1.0.154          | 1.0.157          |
| dev     | `tokio`             | `^1.54.1`   | 1.54.1           | 1.54.1           |
| dev     | `toml`              | `^1.1.3`    | 1.1.3+spec-1.1.0 | 1.1.6+spec-1.1.0 |
| dev     | `trybuild`          | `^1.0.122`  | 1.0.122          | 1.0.122          |

The minimal-version tree locks 221 packages (222 including the root) against
230 resolved dependencies in `Cargo.lock`. Lowering `serde` to `1.0.100` as a
control makes Cargo's resolution conflict name `serde_json v1.0.154`, which
requires `serde ^1.0.220`; lowering `rstest-bdd` to `0.5.0` fails the type
check with `E0433` and `E0425` because the scenario macro API differs. Both
controls were reverted.

## Feature posture

`Cargo.toml` declares no `[features]` table, no `optional` dependency, no
`build.rs`, and no `[build-dependencies]`. Under design §11, a feature first
appearing requires the feature-matrix work, and the baseline contract rejects
either form until then. Runtime dependency features are unchanged from the
spike: `async-trait`, `bytes`, `http`, `http-body`, `http-body-util`, and
`thiserror` keep their defaults.

Development-dependency narrowing in this revision:

- `proptest` is declared `default-features = false, features = ["std"]`. The
  property suites use regex string strategies and the operating system random
  source; the `fork`, `timeout`, and `bit-set` defaults are unused. Six
  packages left the graph: `bit-set`, `bit-vec`, `fnv`, `quick-error`,
  `rusty-fork`, and `wait-timeout`.
- `rstest-bdd` is declared with `default-features = false`. The `diagnostics`
  default enables Fluent localization and `serde` reports that no scenario
  reads. Two optional edges left `rstest-bdd`'s lockfile dependencies; the
  resolved package count did not change because the localization packages are
  unconditional dependencies of `rstest-bdd`.
- Resolved packages fell from 237 to 231 across the narrowing. A probe that
  narrowed `toml` to `std`, `serde`, and `parse` changed no resolved package
  and was reverted.

`tests/dependency_baseline.rs` requires a `feature-rationale` for every
declaration that carries a `features` key (including an explicit empty
`features = []`) or sets `default-features = false`, so each non-default choice
is recorded with its purpose. The features roadmap 1.3.1 relies on remain
enabled: `proptest` `std`; `tokio` `rt`, `rt-multi-thread`, `macros`, `time`,
`sync`, and `net`; `cap-std` `fs_utf8`; and the `rstest-bdd` step-execution
surface.

## Known follow-ups

None.

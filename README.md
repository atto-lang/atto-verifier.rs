# Verify a bounded integer transition invariant

Check that every pair of values in two inclusive intervals satisfies an output interval after addition. Report a concrete counterexample when the invariant fails.

## Input

Provide one row `STATE_MIN STATE_MAX DELTA_MIN DELTA_MAX OUT_MIN OUT_MAX` using signed 64-bit integers. Arithmetic is widened to avoid boundary overflow.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
counterexample state=3 delta=2 result=5
```

Run the tests with `cargo test --locked`.

## Current scope

This checker proves only the declared affine interval property. Source contract extraction, an SMT backend and proof artifacts are future work.

This project covers the scope proposed under `atto-verify.rs`.

## Input limits

Standard input is limited to 1 MiB.

## AI implementation handoff (proposed, not verified)

### Architectural purpose

Own executable checks of narrow arithmetic obligations and independently replayable counterexamples; coordinate general proof infrastructure instead of duplicating it.

### Module boundaries

Current inspected entry point: `src/main.rs`, with `input` module and unit tests. `Cargo.toml` defines the package. Preserve existing examples and CLI behavior. Proposed files (create only after inspecting current tree): obligation.rs: typed inputs; affine.rs: widened interval checker; witness.rs: replay; solver.rs: proposed adapter; tests/fixtures/: valid/invalid controls.

### Dependencies and integration contracts

atto-formal-verification owns shared VC format and certificate policy; atto-spec owns arithmetic semantics; compiler backends export pinned obligations. Pin schema versions and source revisions; reject missing or incompatible inputs rather than silently translating semantics. Backend support must be recorded per target, not inferred from a host-only test.

### Implementation phases

- [ ] Preserve existing affine interval semantics and CLI.
- [ ] Version obligation and verdict schemas, separating invalid input from counterexamples.
- [ ] Add checked machine-integer semantics as separate obligation kind.
- [ ] Implement SMT adapter with timeout/UNKNOWN and replayable witnesses.
- [ ] Integrate backend-emitted obligations and independent proof receipts.

### Acceptance and verification

For valid inclusive intervals, widened sum extrema determine the affine result; compare with exhaustive enumeration on a bounded domain and test signed extrema. Defective endpoint checks must be detected. A widened arithmetic result is not proof of machine-integer overflow safety or lowering refinement.

Run `cargo fmt --check`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings` where supported; execute documented examples and assert stdout, stderr and exit status. Record toolchain, exact head/tree SHA, commands, actual steps, results, fixture counts and negative controls. These commands are proposed gates, not an executed receipt. Distinguish bounded models, solver proofs, unit tests and actual generated guest execution.

### Agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions first. Inspect main, existing PRs, issues and relevant legacy work. Update existing candidates rather than duplicate changes; resolve conflicts semantically and requalify changed trees. Start each implementation slice with a failing regression and a scoped draft PR. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance) contracts; distinguish Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime support where applicable. Zero-step CI is NOT_EXECUTED. Alternate private CI requires independently approved exact source/destination transfer, verified tree identity and no cross-org credentials. Preserve all review gates. At handoff record status, blockers and the next smallest testable slice.
## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Checks a declared bounded affine interval property and reports a counterexample if violated. This is not source-level verification, SMT proof or whole-program safety. Distinguish proved, counterexample, unsupported and inconclusive; no qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang formal program verification CLI.

### Responsibilities

Verification, proof discharge, counterexamples and incremental proofs.

### Command-line interface

Target launcher interface:

```bash
atto verify --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-verifier.rs |
| Language | Rust |
| Category | formal-verification |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, formal-verification |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->

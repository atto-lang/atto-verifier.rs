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

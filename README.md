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

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Checks a declared bounded affine interval property and reports a counterexample if violated. This is not source-level verification, SMT proof or whole-program safety. Distinguish proved, counterexample, unsupported and inconclusive; no qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.

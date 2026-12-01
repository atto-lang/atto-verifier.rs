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

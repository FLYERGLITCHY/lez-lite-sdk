# Solution: LP-0011 — Minimal Rust SDK for LEZ Programs

**Submitted by:** FLYERGLITCHY

## Summary

LEZ Lite SDK is a minimal Rust SDK layer for LEZ programs. It reduces repetitive
entrypoint routing, instruction encoding, byte decoding, deterministic error
handling, and CPI instruction construction while keeping program semantics
explicit and generated code inspectable.

The implementation deliberately avoids a framework-style DSL. It does not
generate account schemas, fetch accounts, infer authorization rules, or hide CPI
account lists.

## Repository

- **Repo:** https://github.com/FLYERGLITCHY/lez-lite-sdk
- **Commit:** TBD
- **Demo video:** TBD

## Approach

The repository is split into three crates:

- `lez-lite-sdk-core`: runtime types, account helpers, deterministic errors, and
  little-endian encoding/decoding traits.
- `lez-lite-sdk-macros`: `#[program]` and `#[function]` macros that generate a
  deterministic router, instruction encoders, and CPI builders.
- `lez-lite-sdk`: public re-export crate used by program authors.

Program authors write ordinary Rust handlers:

```rust
#[lez_lite_sdk::program]
mod counter {
    #[lez_lite_sdk::function]
    pub fn increment(accounts: &mut [AccountInfo], amount: u64) -> ProgramResult {
        // explicit account validation and mutation
    }
}
```

The macro generates:

- instruction discriminant constants,
- `encode_<instruction>` helpers,
- `cpi_<instruction>` builders with explicit account metadata,
- `dispatch(input, accounts)` with deterministic errors.

## Success Criteria Checklist

- [x] `#[program]` module annotation.
- [x] Per-instruction `#[function]` annotation.
- [x] Stable Rust workspace.
- [x] Generated deterministic router.
- [x] Byte decoding for handler arguments.
- [x] Deterministic errors for empty input, unknown discriminants, malformed
  input, and trailing bytes.
- [x] Explicit CPI builder API.
- [x] No auto-generated account schemas or IDL.
- [x] No hidden reflection-based dispatch.
- [x] No implicit account fetching.
- [x] No implicit authorization rules.
- [x] Counter example.
- [x] CPI example.
- [x] Integration tests for routing, malformed input, and CPI construction.
- [ ] `cargo expand` output attached.
- [ ] Compile-time timing report attached.
- [ ] End-to-end LEZ standalone sequencer demo attached.
- [ ] Narrated video walkthrough attached.

## FURPS Self-Assessment

### Functionality

The SDK provides the minimum ergonomic layer described by LP-0011: program and
function annotations, routing, encoding/decoding, and CPI construction.

### Usability

The README shows the full counter example and the repository includes a CPI
example. Generated functions have predictable names.

### Reliability

Invalid instruction inputs fail closed with typed errors. Account validation is
left explicit in program handlers.

### Performance

The SDK performs simple byte decoding and direct dispatch. Macro compile-time
overhead should be measured with `cargo build --timings` before final
submission.

### Supportability

The workspace has GitHub Actions CI and a short design document explaining the
instruction format, router generation, CPI construction, and non-goals.

## Supporting Materials

- README: `README.md`
- Design: `docs/design.md`
- LP-0011 checklist: `docs/lp-0011-checklist.md`
- GitHub setup: `docs/github-submit.md`

## Terms & Conditions

By submitting this solution, I confirm that I have read and agree to the Lambda
Prize Terms & Conditions.


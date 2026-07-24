# LP-0011 Checklist

Status as of 2026-07-24: LP-0011 is Draft, not yet payable.

## Functionality

- [x] Hello-world ergonomics with `#[program]` and `#[function]`.
- [x] Generated deterministic instruction router.
- [x] Byte decoding for handler arguments.
- [x] Deterministic error codes for empty, malformed, unknown, and trailing
  input.
- [x] Small explicit CPI builder API.
- [x] No account schemas, hidden account fetching, IDL generation, or implicit
  authorization rules.
- [x] Counter example.
- [x] CPI example.
- [x] Unit/integration tests for routing, decoding, error handling, and CPI
  construction.
- [ ] `cargo expand` output committed under `docs/`.
- [ ] Standalone LEZ sequencer demo with `RISC0_DEV_MODE=0`.
- [ ] Recorded narrated video demo.

## Reliability

- [x] Invalid discriminants produce documented errors.
- [x] Malformed byte input fails closed.
- [x] Wrong/missing account sets can be surfaced through explicit handler
  validation.
- [ ] LEZ runtime adapter tests.

## Performance

- [ ] `cargo build --timings` report.
- [ ] Macro expansion size report.

## Submission work remaining after LP-0011 opens

1. Port or adapt examples to the then-current LEZ program ABI.
2. Run examples against a clean standalone sequencer.
3. Capture `RISC0_DEV_MODE=0` terminal output.
4. Generate and commit `cargo expand` output.
5. Package a narrated video walkthrough.
6. Submit `solutions/LP-0011.md` to `logos-co/lambda-prize`.


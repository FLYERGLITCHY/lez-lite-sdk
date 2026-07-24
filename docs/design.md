# Design

## Non-goal: framework magic

The SDK does not infer account schemas, generate IDLs, fetch accounts, or invent
authorization rules. Handlers still receive explicit accounts and ordinary Rust
arguments.

## Instruction format

Instruction data starts with one byte:

```text
[discriminant: u8][argument bytes...]
```

Arguments are encoded in little-endian order using the `Encode` trait.
Decoding uses the matching `Decode` trait and rejects trailing bytes.

## Routing

`#[program]` scans functions annotated with `#[function]` in source order. It
assigns discriminants starting at zero and generates a `dispatch` function.

Invalid cases return deterministic errors:

- empty instruction data -> `ProgramError::EmptyInstruction`
- unknown discriminant -> `ProgramError::UnknownInstruction`
- short input -> `ProgramError::MalformedInput`
- trailing bytes -> `ProgramError::TrailingBytes`

## CPI construction

For each instruction the macro emits:

- `encode_<instruction>(...) -> Vec<u8>`
- `cpi_<instruction>(program_id, accounts, ...) -> Instruction`

The CPI builder does not hide account lists. The caller passes explicit
`AccountMeta` values.

## Extension points

Near-term additions:

- compile-time duplicate discriminant checks if custom discriminants are added,
- optional `cargo expand` snapshot generation in CI,
- LEZ-native `AccountInfo` adapters once the exact current testnet interfaces
  settle,
- an example that executes against a standalone LEZ sequencer.


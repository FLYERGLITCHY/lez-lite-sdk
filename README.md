# LEZ Lite SDK

Minimal Rust SDK layer for LEZ programs, prepared for Lambda Prize LP-0011.

The goal is deliberately small: remove repetitive entrypoint routing,
instruction encoding, byte decoding, and CPI-construction boilerplate while
keeping generated code inspectable and program semantics explicit.

## Status

This repository is a first-ready scaffold for the draft LP-0011 prize. LP-0011
is not payable yet as of 2026-07-24, so this project is meant to be pushed to
GitHub and advanced until the prize becomes Open.

## Crates

- `lez-lite-sdk-core`: runtime types, errors, account helpers, encoding.
- `lez-lite-sdk-macros`: `#[program]` and `#[function]` proc macros.
- `lez-lite-sdk`: public re-export crate for program authors.

## Example

```rust
use lez_lite_sdk::{function, program, AccountInfo, ProgramError, ProgramResult};

#[program]
pub mod counter {
    use super::*;

    #[function]
    pub fn increment(accounts: &mut [AccountInfo], amount: u64) -> ProgramResult {
        let account = accounts
            .get_mut(0)
            .ok_or(ProgramError::AccountMissing { index: 0 })?;
        let current = account.read_u64_le(0, 0)?;
        account.write_u64_le(0, 0, current + amount)
    }
}
```

The macro generates:

- a deterministic discriminant per instruction,
- an `encode_increment(...)` helper,
- a `cpi_increment(...)` instruction builder,
- a `dispatch(input, accounts)` router with deterministic errors.

## Commands

```bash
cargo test --workspace
cargo build --workspace
```

When the prize opens, add:

```bash
cargo install cargo-expand
cargo expand -p counter-example > docs/generated-counter-expanded.rs
cargo build --timings
```

## LP-0011 fit

This repository targets the LP-0011 shape:

- single module annotation: `#[lez_lite_sdk::program]`,
- per-instruction annotations: `#[lez_lite_sdk::function]`,
- deterministic router and decoding,
- small CPI API,
- no account DSL, IDL generation, implicit fetching, or hidden authorization,
- examples and tests.

See `docs/lp-0011-checklist.md` for the current compliance map.

## License

MIT OR Apache-2.0.


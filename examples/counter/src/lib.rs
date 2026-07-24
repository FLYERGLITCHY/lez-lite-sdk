use lez_lite_sdk::{function, program, AccountInfo, ProgramError, ProgramResult};

#[program]
pub mod counter {
    use super::*;

    #[function]
    pub fn increment(accounts: &mut [AccountInfo], amount: u64) -> ProgramResult {
        let account = accounts
            .get_mut(0)
            .ok_or(ProgramError::AccountMissing { index: 0 })?;
        let value = account.read_u64_le(0, 0)?;
        account.write_u64_le(0, 0, value + amount)
    }

    #[function]
    pub fn decrement(accounts: &mut [AccountInfo], amount: u64) -> ProgramResult {
        let account = accounts
            .get_mut(0)
            .ok_or(ProgramError::AccountMissing { index: 0 })?;
        let value = account.read_u64_le(0, 0)?;
        account.write_u64_le(0, 0, value.saturating_sub(amount))
    }
}


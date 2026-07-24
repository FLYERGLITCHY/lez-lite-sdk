use lez_lite_sdk::{function, program, AccountInfo, AccountMeta, ProgramId, ProgramResult};

#[program]
pub mod callee {
    use super::*;

    #[function]
    pub fn touch(accounts: &mut [AccountInfo], value: u64) -> ProgramResult {
        accounts[0].write_u64_le(0, 0, value)
    }
}

pub fn build_touch_call(program_id: ProgramId, value: u64) -> lez_lite_sdk::Instruction {
    callee::cpi_touch(program_id, vec![AccountMeta::new(0, false, true)], value)
}


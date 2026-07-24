use lez_lite_sdk::{
    function, program, AccountInfo, AccountMeta, ProgramError, ProgramId, ProgramResult,
};

const PROGRAM_ID: ProgramId = ProgramId::new([7; 32]);

#[program]
mod counter {
    use lez_lite_sdk::{function, AccountInfo, ProgramError, ProgramResult};

    #[function]
    pub fn increment(accounts: &mut [AccountInfo], amount: u64) -> ProgramResult {
        let account = accounts
            .get_mut(0)
            .ok_or(ProgramError::AccountMissing { index: 0 })?;
        let current = account.read_u64_le(0, 0)?;
        account.write_u64_le(0, 0, current + amount)
    }

    #[function]
    pub fn reset(accounts: &mut [AccountInfo]) -> ProgramResult {
        let account = accounts
            .get_mut(0)
            .ok_or(ProgramError::AccountMissing { index: 0 })?;
        account.write_u64_le(0, 0, 0)
    }
}

#[test]
fn generated_router_dispatches_by_discriminant() {
    let mut accounts = vec![AccountInfo::new([1; 32], PROGRAM_ID, 8)];
    let data = counter::encode_increment(5);

    counter::dispatch(&data, &mut accounts).unwrap();

    assert_eq!(accounts[0].read_u64_le(0, 0).unwrap(), 5);
    assert_eq!(counter::INCREMENT_DISCRIMINANT, 0);
    assert_eq!(counter::RESET_DISCRIMINANT, 1);
}

#[test]
fn generated_router_rejects_unknown_discriminants() {
    let mut accounts = vec![AccountInfo::new([1; 32], PROGRAM_ID, 8)];
    let err = counter::dispatch(&[99], &mut accounts).unwrap_err();

    assert_eq!(err, ProgramError::UnknownInstruction { discriminant: 99 });
}

#[test]
fn generated_router_rejects_trailing_bytes() {
    let mut accounts = vec![AccountInfo::new([1; 32], PROGRAM_ID, 8)];
    let mut data = counter::encode_increment(5);
    data.push(1);

    let err = counter::dispatch(&data, &mut accounts).unwrap_err();

    assert_eq!(err, ProgramError::TrailingBytes { count: 1 });
}

#[test]
fn generated_cpi_builder_uses_same_encoding() {
    let ix = counter::cpi_increment(
        PROGRAM_ID,
        vec![AccountMeta::new(0, false, true)],
        11,
    );

    assert_eq!(ix.program_id, PROGRAM_ID);
    assert_eq!(ix.accounts, vec![AccountMeta::new(0, false, true)]);
    assert_eq!(ix.data, counter::encode_increment(11));
}


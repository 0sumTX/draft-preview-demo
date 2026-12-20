//! Simulate a swap against fixed devnet test reserves. No tokens move.
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, msg,
    program_error::ProgramError, pubkey::Pubkey,
};

const PREVIEW_ID: Option<Pubkey> = match option_env!("DRAFT_PROGRAM_ID") {
    Some(id) => Some(Pubkey::from_str_const(id)),
    None => None,
};

// Whole test units. The same fee-free constant-product quote for every reviewer.
const INPUT_USDC: u64 = 1_000;
const POOL_USDC: u64 = 199_000;
const POOL_USDT: u64 = 199_000;
const OUTPUT_USDT: u64 = POOL_USDT * INPUT_USDC / (POOL_USDC + INPUT_USDC);
const BELOW_MINIMUM: u32 = 6000;

entrypoint!(process);

fn process(program_id: &Pubkey, _accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    if PREVIEW_ID.is_some_and(|expected| expected != *program_id) {
        return Err(ProgramError::IncorrectProgramId);
    }
    let bytes = data
        .try_into()
        .map_err(|_| ProgramError::InvalidInstructionData)?;
    let minimum_usdt = u64::from_le_bytes(bytes);
    msg!("{} USDC -> {} USDT", INPUT_USDC, OUTPUT_USDT);
    if OUTPUT_USDT >= minimum_usdt {
        msg!("Swap accepted at {} USDT", OUTPUT_USDT);
        Ok(())
    } else {
        msg!("Swap rejected");
        Err(ProgramError::Custom(BELOW_MINIMUM))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(minimum: u64) -> ProgramResult {
        process(&PREVIEW_ID.unwrap_or_default(), &[], &minimum.to_le_bytes())
    }

    #[test]
    fn accepts_output_above_the_minimum() {
        assert_eq!(quote(994), Ok(()));
    }

    #[test]
    fn accepts_output_equal_to_the_minimum() {
        assert_eq!(quote(995), Ok(()));
    }

    #[test]
    fn rejects_output_below_the_minimum() {
        assert_eq!(quote(996), Err(ProgramError::Custom(BELOW_MINIMUM)));
    }

    #[test]
    fn rejects_a_missing_minimum() {
        assert_eq!(
            process(&PREVIEW_ID.unwrap_or_default(), &[], &[]),
            Err(ProgramError::InvalidInstructionData)
        );
    }
}

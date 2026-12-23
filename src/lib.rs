//! One simulated swap in a private test ledger. No tokens move.
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, program_error::ProgramError,
    pubkey::Pubkey,
};

const PREVIEW_ID: Option<Pubkey> = match option_env!("DRAFT_PROGRAM_ID") {
    Some(id) => Some(Pubkey::from_str_const(id)),
    None => None,
};

// Fixed 1:1 rate, whole test units, one 50-basis-point fee on gross output.
const INPUT_USDC: u64 = 1_000;
const GROSS_USDT: u64 = INPUT_USDC;
const FEE_USDT: u64 = GROSS_USDT * 50 / 10_000;
const BELOW_MINIMUM: u32 = 6000;
// USDC trader/pool, then USDT pool/trader/fee vault. One fill per fixture.
const BEFORE: [u64; 5] = [INPUT_USDC, 0, GROSS_USDT, 0, 0];

entrypoint!(process);

fn process(program_id: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    if PREVIEW_ID.is_some_and(|expected| expected != *program_id) {
        return Err(ProgramError::IncorrectProgramId);
    }
    // The original instruction is an untagged u64, including values starting with 1.
    let preview = accounts.is_empty() && data.len() == 9 && data[0] == 1;
    let data = if preview { &data[1..] } else { data };
    let minimum = u64::from_le_bytes(
        data.try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    );
    let quoted = GROSS_USDT - FEE_USDT;
    if quoted < minimum {
        return Err(ProgramError::Custom(BELOW_MINIMUM));
    }
    let fill = |ledger: &mut [u8]| settle(ledger, GROSS_USDT, minimum);
    if preview {
        let mut scratch = [0; 40];
        for (part, value) in scratch.chunks_exact_mut(8).zip(BEFORE) {
            part.copy_from_slice(&value.to_le_bytes());
        }
        fill(&mut scratch)?;
        // Report the actual settlement, even if the quote and the payout disagree.
        let balance = |i: usize| u64::from_le_bytes(scratch[i..i + 8].try_into().unwrap());
        solana_program::msg!("Trader receives {} USDT", balance(24));
        solana_program::msg!("Fee vault receives {} USDT", balance(32));
        return Ok(());
    }
    let Some(ledger) = accounts.first() else {
        return Ok(()); // Quote only.
    };
    if ledger.owner != program_id || !ledger.is_writable {
        return Err(ProgramError::InvalidAccountData);
    }

    let mut data = ledger.try_borrow_mut_data()?;
    fill(&mut data)?;
    let credit = u64::from_le_bytes(data[32..40].try_into().unwrap());
    solana_program::msg!("Fee vault credit: {} USDT", credit);
    Ok(())
}

fn settle(ledger: &mut [u8], gross: u64, minimum: u64) -> ProgramResult {
    let payout = gross - FEE_USDT;
    let vault_credit = GROSS_USDT - payout;
    if payout < minimum {
        return Err(ProgramError::Custom(BELOW_MINIMUM));
    }
    let after = [0, INPUT_USDC, 0, payout, vault_credit];
    if ledger.len() != 40
        || !ledger
            .chunks_exact(8)
            .zip(BEFORE)
            .all(|(part, value)| part == value.to_le_bytes())
    {
        return Err(ProgramError::InvalidAccountData);
    }
    for (part, value) in ledger.chunks_exact_mut(8).zip(after) {
        part.copy_from_slice(&value.to_le_bytes());
    }
    Ok(())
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

    #[test]
    fn simulates_the_fee_split_without_accounts() {
        let preview = |minimum: u64| {
            let mut data = [1; 9];
            data[1..].copy_from_slice(&minimum.to_le_bytes());
            process(&PREVIEW_ID.unwrap_or_default(), &[], &data)
        };
        assert_eq!(preview(980), Ok(()));
        assert_eq!(preview(995), Ok(()));
        assert_eq!(preview(996), Err(ProgramError::Custom(BELOW_MINIMUM)));
    }

    #[test]
    fn rejects_unknown_preview_instructions() {
        assert_eq!(
            process(&PREVIEW_ID.unwrap_or_default(), &[], &[2; 9]),
            Err(ProgramError::InvalidInstructionData)
        );
    }

    #[test]
    fn settlement_conserves_balances_and_meets_the_minimum() {
        let owner = PREVIEW_ID.unwrap_or_default();
        let key = Pubkey::new_unique();
        let mut lamports = 1_000_000;
        let mut ledger = [0; 40];
        ledger[..8].copy_from_slice(&1_000u64.to_le_bytes());
        ledger[16..24].copy_from_slice(&1_000u64.to_le_bytes());
        let account =
            AccountInfo::new(&key, false, true, &mut lamports, &mut ledger, &owner, false);
        process(&owner, &[account], &980u64.to_le_bytes()).unwrap();
        let balance = |i: usize| u64::from_le_bytes(ledger[i..i + 8].try_into().unwrap());
        assert_eq!((balance(0), balance(8)), (0, 1_000));
        assert_eq!(balance(16), 0);
        assert_eq!(balance(24) + balance(32), 1_000);
        assert!(balance(24) >= 980);
        assert!(balance(32) > 0);
    }
}

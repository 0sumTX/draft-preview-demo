//! A one-byte score check for the Draft devnet preview.
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, msg,
    program_error::ProgramError, pubkey::Pubkey,
};

const PREVIEW_ID: Option<Pubkey> = match option_env!("DRAFT_PROGRAM_ID") {
    Some(id) => Some(Pubkey::from_str_const(id)),
    None => None,
};
const HIGH_SCORE: u8 = 42;

entrypoint!(process);

fn process(program_id: &Pubkey, _accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    if PREVIEW_ID.is_some_and(|expected| expected != *program_id) {
        return Err(ProgramError::IncorrectProgramId);
    }
    let &[score] = data else {
        return Err(ProgramError::InvalidInstructionData);
    };
    if score > HIGH_SCORE {
        msg!("New high score: {}", score);
    } else if score == HIGH_SCORE {
        msg!("Tie at {}", HIGH_SCORE);
    } else {
        msg!("Record stands at {}", HIGH_SCORE);
    }
    Ok(())
}

use pinocchio::{
    account_info::AccountInfo,
    instruction::{Seed, Signer},
    program_error::ProgramError,
    pubkey::{self, Pubkey},
    sysvars::rent::Rent,
    ProgramResult,
};

use pinocchio_system::instructions::CreateAccount;

use crate::{error::KillSwitchError, state::KillSwitchState};

pub fn process_enable(accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    let [payer_acc, kill_switch_acc, sysvar_rent_acc, _system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !payer_acc.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    if !kill_switch_acc.data_is_empty() {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    KillSwitchState::validate_pda(data[32], kill_switch_acc.key(), &data[..32])?;

    KillSwitchState::enable(
        unsafe { kill_switch_acc.borrow_mut_data_unchecked() },
        &payer_acc.key(),
    )?;
    Ok(())
}

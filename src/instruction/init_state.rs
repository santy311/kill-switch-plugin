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

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, shank::ShankType)]
pub struct InitializeKillSwitchStateIxData {
    pub app_id: [u8; 32],
    pub number_of_accounts: u64,
}

pub fn process_initialize_kill_switch_state(
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    let [payer_acc, kill_switch_acc, sysvar_rent_acc, _system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !payer_acc.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    if !kill_switch_acc.data_is_empty() {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let seeds = &[KillSwitchState::SEED.as_bytes(), &data[..32]];
    let (pda_kill_switch, kill_switch_bump) = pubkey::find_program_address(seeds, &crate::ID);

    if pda_kill_switch.ne(kill_switch_acc.key()) {
        return Err(ProgramError::InvalidAccountOwner);
    }

    // subtract the app id and add the flag
    let acc_len = (data.len() - 31) as usize;
    let rent = Rent::from_account_info(sysvar_rent_acc)?;

    let bump_binding = [kill_switch_bump];
    let signer_seeds = [
        Seed::from(KillSwitchState::SEED.as_bytes()),
        Seed::from(&data[..32]),
        Seed::from(&bump_binding),
    ];
    let signers = [Signer::from(&signer_seeds[..])];

    CreateAccount {
        from: payer_acc,
        to: kill_switch_acc,
        space: acc_len as u64,
        owner: &crate::ID,
        lamports: rent.minimum_balance(acc_len),
    }
    .invoke_signed(&signers)?;

    KillSwitchState::initialize(
        unsafe { kill_switch_acc.borrow_mut_data_unchecked() },
        &data[33..],
    )?;

    Ok(())
}

use pinocchio::{program_error::ProgramError, pubkey::Pubkey};

use crate::error::KillSwitchError;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, shank::ShankAccount)]
pub struct KillSwitchState {
    pub number_of_accounts: u8,
    pub is_enabled: u8,
    _padding: [u8; 7],
}

impl KillSwitchState {
    pub const SEED: &str = "kill-switch";

    pub fn validate_pda(bump: u8, pda: &Pubkey, app_id: &[u8]) -> Result<(), ProgramError> {
        let seeds = &[Self::SEED.as_bytes(), app_id];
        let derived = pinocchio_pubkey::derive_address(seeds, Some(bump), &crate::ID);
        if derived != *pda {
            return Err(KillSwitchError::PdaMismatch.into());
        }
        Ok(())
    }

    pub fn initialize(acc_data: &mut [u8], data: &[u8]) -> Result<(), ProgramError> {
        let number_of_accounts = data[0];

        // Check the number of accounts is provided
        if data.len() - 1 != number_of_accounts as usize * 32 {
            return Err(ProgramError::InvalidInstructionData);
        }

        acc_data[0] = 0; // Initialize the kill switch to disabled
        acc_data[1..].copy_from_slice(data);
        Ok(())
    }

    pub fn kill(acc_data: &mut [u8], killer_pubkey: &Pubkey) -> Result<(), ProgramError> {
        if acc_data[0] == 0 {
            return Err(KillSwitchError::KillSwitchNotEnabled.into());
        }
        let number_of_accounts = acc_data[1];

        for pubkey in acc_data[2..(2 + number_of_accounts as usize * 32)].chunks(32) {
            if pubkey == killer_pubkey {
                acc_data[0] = 0;
                return Ok(());
            }
        }
        Err(KillSwitchError::InvalidMember.into())
    }

    pub fn enable(acc_data: &mut [u8], enabler_pubkey: &Pubkey) -> Result<(), ProgramError> {
        let enabled_accounts = acc_data[0];
        let number_of_accounts = acc_data[1];

        let start_index = 2 + enabled_accounts as usize * 32;
        let end_index = 2 + number_of_accounts as usize * 32;

        for (i, pubkey) in acc_data[start_index..end_index].chunks(32).enumerate() {
            if pubkey == enabler_pubkey.as_ref() {
                let current_index = start_index + i * 32;
                let temp: [u8; 32] = acc_data[current_index..current_index + 32]
                    .try_into()
                    .map_err(|_| KillSwitchError::SwapSliceError)?;
                acc_data[current_index..current_index + 32]
                    .copy_from_slice(enabler_pubkey.as_ref());
                acc_data[start_index..start_index + 32].copy_from_slice(&temp);
                acc_data[0] += 1;
                return Ok(());
            }
        }

        Err(KillSwitchError::InvalidMember.into())
    }
}

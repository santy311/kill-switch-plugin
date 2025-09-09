use pinocchio::program_error::ProgramError;

pub mod enable;
pub mod init_state;
pub mod kill;

pub use enable::*;
pub use init_state::*;
pub use kill::*;

#[repr(u8)]
pub enum KillSwitchInstruction {
    InitializeState,
    Kill,
    Enable,
}

impl TryFrom<&u8> for KillSwitchInstruction {
    type Error = ProgramError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match *value {
            0 => Ok(KillSwitchInstruction::InitializeState),
            1 => Ok(KillSwitchInstruction::Kill),
            2 => Ok(KillSwitchInstruction::Enable),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
}

mod idl_gen {
    use super::InitializeKillSwitchStateIxData;

    #[derive(shank::ShankInstruction)]
    enum _KillSwitchInstruction {
        #[account(0, writable, signer, name = "payer_acc", desc = "Fee payer account")]
        #[account(1, writable, name = "state_acc", desc = "New State account")]
        #[account(2, name = "sysvar_rent_acc", desc = "Sysvar rent account")]
        #[account(3, name = "system_program_acc", desc = "System program account")]
        InitializeState(InitializeKillSwitchStateIxData),
        #[account(0, writable, signer, name = "payer_acc", desc = "Fee payer account")]
        #[account(1, writable, name = "kill_switch_acc", desc = "Kill switch account")]
        Kill,
        #[account(0, writable, signer, name = "payer_acc", desc = "Fee payer account")]
        #[account(1, writable, name = "kill_switch_acc", desc = "Kill switch account")]
        Enable,
    }
}

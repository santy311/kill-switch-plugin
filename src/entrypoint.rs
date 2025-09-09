#![allow(unexpected_cfgs)]
use crate::instruction::{self, KillSwitchInstruction};
use pinocchio::{
    account_info::AccountInfo, default_panic_handler, msg, no_allocator, program_entrypoint,
    program_error::ProgramError, pubkey::Pubkey, ProgramResult,
};

// This is the entrypoint for the program.
program_entrypoint!(process_instruction);
//Do not allocate memory.
no_allocator!();
// Use the no_std panic handler.
default_panic_handler!();

#[inline(always)]
fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Processing instruction");
    let (ix_disc, instruction_data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    msg!("Ix discriminator");
    match KillSwitchInstruction::try_from(ix_disc)? {
        KillSwitchInstruction::InitializeState => {
            msg!("Ix:0");
            instruction::process_initialize_kill_switch_state(accounts, instruction_data)?;
            Ok(())
        }
        KillSwitchInstruction::Kill => {
            msg!("Ix:2");
            instruction::process_kill(accounts, instruction_data)?;
            Ok(())
        }
        KillSwitchInstruction::Enable => {
            msg!("Ix:3");
            instruction::process_enable(accounts, instruction_data)?;
            Ok(())
        }
    }
}

use pinocchio::program_error::ProgramError;

#[derive(Clone, PartialEq, shank::ShankType)]
pub enum KillSwitchError {
    // invalid instruction data
    InvalidInstructionData,
    // pda mismatch
    PdaMismatch,
    // Invalid Owner
    InvalidMember,
    // Kill Switch Not Enabled
    KillSwitchNotEnabled,
    // Kill Switch Already Enabled
    KillSwitchAlreadyEnabled,
    // Swap Slice Error
    SwapSliceError,
}

impl From<KillSwitchError> for ProgramError {
    fn from(e: KillSwitchError) -> Self {
        Self::Custom(e as u32)
    }
}

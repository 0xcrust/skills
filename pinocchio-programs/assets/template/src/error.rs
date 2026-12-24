use pinocchio::error::ProgramError;

/// Clients see these as `custom program error: 0x<n>`.
#[repr(u32)]
pub enum EscrowError {
    ZeroAmount = 0,
    WrongEscrow = 1,
    WrongMint = 2,
    TermsChanged = 3,
}

impl From<EscrowError> for ProgramError {
    fn from(e: EscrowError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

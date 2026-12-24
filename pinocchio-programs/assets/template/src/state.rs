use pinocchio::{
    account::{Ref, RefMut},
    error::ProgramError,
    AccountView, Address,
};

pub const ESCROW_SEED: &[u8] = b"escrow";

/// Every field is a byte or a byte array, so alignment is 1, there is no
/// padding, and any bytes are a valid value. That is what makes the casts sound.
#[repr(C)]
pub struct Escrow {
    pub discriminator: u8,
    pub bump: u8,
    pub seed: [u8; 8],
    pub maker: Address,
    pub mint_a: Address,
    pub mint_b: Address,
    pub receive: [u8; 8],
}

const _: () = assert!(core::mem::align_of::<Escrow>() == 1);
const _: () = assert!(core::mem::size_of::<Escrow>() == 114);

impl Escrow {
    pub const LEN: usize = core::mem::size_of::<Self>();
    /// Distinct per account type, never 0 (a fresh account is all zeros).
    pub const DISCRIMINATOR: u8 = 1;

    /// Owner, length, borrow and type checks, then a zero-copy view.
    pub fn load(a: &AccountView) -> Result<Ref<'_, Self>, ProgramError> {
        if !a.owned_by(&crate::ID) {
            return Err(ProgramError::InvalidAccountOwner);
        }
        let data = a.try_borrow()?;
        if data.len() != Self::LEN || data[0] != Self::DISCRIMINATOR {
            return Err(ProgramError::InvalidAccountData);
        }
        // SAFETY: length checked; alignment 1; all bit patterns valid.
        Ok(Ref::map(data, |d| unsafe { &*(d.as_ptr() as *const Self) }))
    }

    /// For a just-created account only (no discriminator check).
    pub fn init_mut(a: &mut AccountView) -> Result<RefMut<'_, Self>, ProgramError> {
        if !a.owned_by(&crate::ID) {
            return Err(ProgramError::InvalidAccountOwner);
        }
        let data = a.try_borrow_mut()?;
        if data.len() != Self::LEN || data[0] != 0 {
            return Err(ProgramError::AccountAlreadyInitialized);
        }
        // SAFETY: as in `load`; the RefMut guarantees exclusivity.
        Ok(RefMut::map(data, |d| unsafe {
            &mut *(d.as_mut_ptr() as *mut Self)
        }))
    }
}

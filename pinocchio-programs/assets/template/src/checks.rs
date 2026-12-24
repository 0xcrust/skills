//! Every check Anchor would generate has to be written. Keep them in one place.
use pinocchio::{error::ProgramError, AccountView, Address, ProgramResult};
use pinocchio_token::state::{Account as TokenAccount, Mint};

#[inline(always)]
pub fn signer(a: &AccountView) -> ProgramResult {
    if !a.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    Ok(())
}

/// The runtime already rejects illegal writes; this fails early and clearly.
#[inline(always)]
pub fn writable(a: &AccountView) -> ProgramResult {
    if !a.is_writable() {
        return Err(ProgramError::Immutable);
    }
    Ok(())
}

#[inline(always)]
pub fn address(a: &AccountView, expected: &Address) -> ProgramResult {
    if a.address() != expected {
        return Err(ProgramError::InvalidArgument);
    }
    Ok(())
}

/// A classic SPL Token mint. Returns its decimals.
///
/// `Mint::from_account_view` also accepts Token-2022 accounts, so the owner is
/// pinned here first. This program does not handle Token-2022 extensions.
pub fn mint(a: &AccountView) -> Result<u8, ProgramError> {
    if !a.owned_by(&pinocchio_token::ID) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    Ok(Mint::from_account_view(a)?.decimals())
}

/// A classic SPL Token account with the given mint and authority.
/// Returns its balance. The borrow ends here, so a CPI can follow.
pub fn token_account(
    a: &AccountView,
    mint: &Address,
    authority: &Address,
) -> Result<u64, ProgramError> {
    if !a.owned_by(&pinocchio_token::ID) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    let t = TokenAccount::from_account_view(a)?;
    if t.mint() != mint || t.owner() != authority {
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(t.amount())
}

/// The canonical associated token account of `wallet` for a classic SPL mint.
/// Costs a PDA search; use it where the exact account matters (the vault).
pub fn ata(a: &AccountView, wallet: &Address, mint: &Address) -> ProgramResult {
    let (expected, _) = Address::derive_program_address(
        &[
            wallet.as_array().as_slice(),
            pinocchio_token::ID.as_array().as_slice(),
            mint.as_array().as_slice(),
        ],
        &pinocchio_associated_token_account::ID,
    )
    .ok_or(ProgramError::InvalidSeeds)?;
    address(a, &expected)
}

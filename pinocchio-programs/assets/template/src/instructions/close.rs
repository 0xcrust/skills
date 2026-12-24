use pinocchio::{cpi::Signer, error::ProgramError, AccountView, ProgramResult};
use pinocchio_token::instructions::{CloseAccount, TransferChecked};

/// Empties and closes the vault, then closes the escrow. Rent goes to `maker`.
///
/// Callers must already have validated every account.
#[allow(clippy::too_many_arguments)]
pub(super) fn settle(
    escrow: &mut AccountView,
    vault: &AccountView,
    mint_a: &AccountView,
    destination: &AccountView,
    maker: &mut AccountView,
    amount: u64,
    decimals: u8,
    signer: Signer,
) -> ProgramResult {
    // Send the whole balance: a donation to the vault must not block closing.
    TransferChecked::new(vault, mint_a, destination, escrow, amount, decimals)
        .invoke_signed(core::slice::from_ref(&signer))?;
    CloseAccount::new(vault, maker, escrow).invoke_signed(&[signer])?;

    // Move lamports, then close. Order matters: CPIs are done by now.
    let total = maker
        .lamports()
        .checked_add(escrow.lamports())
        .ok_or(ProgramError::ArithmeticOverflow)?;
    maker.set_lamports(total);
    escrow.set_lamports(0);
    escrow.close()
}

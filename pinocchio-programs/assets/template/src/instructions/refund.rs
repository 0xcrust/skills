use pinocchio::{
    cpi::{Seed, Signer},
    error::ProgramError,
    AccountView, ProgramResult,
};

use crate::{
    checks,
    error::EscrowError,
    state::{Escrow, ESCROW_SEED},
};

/// Data: none
///
/// Accounts: maker (s,w), escrow (w), mint_a, vault (w), maker_ata_a (w),
/// token_program
pub fn refund(accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [maker, escrow, mint_a, vault, maker_ata_a, token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !data.is_empty() {
        return Err(ProgramError::InvalidInstructionData);
    }
    checks::signer(maker)?;
    checks::address(token_program, &pinocchio_token::ID)?;

    let (seed, bump) = {
        let state = Escrow::load(escrow)?;
        if &state.maker != maker.address() {
            return Err(EscrowError::WrongEscrow.into());
        }
        if &state.mint_a != mint_a.address() {
            return Err(EscrowError::WrongMint.into());
        }
        (state.seed, state.bump)
    };
    let decimals = checks::mint(mint_a)?;
    checks::ata(vault, escrow.address(), mint_a.address())?;
    let amount = checks::token_account(vault, mint_a.address(), escrow.address())?;

    let bump_seed = [bump];
    // Copied: the seeds must not borrow `maker`, which `settle` takes as `&mut`.
    let maker_key = *maker.address();
    let seeds = [
        Seed::from(ESCROW_SEED),
        Seed::from(maker_key.as_array()),
        Seed::from(&seed),
        Seed::from(&bump_seed),
    ];
    super::close::settle(
        escrow,
        vault,
        mint_a,
        maker_ata_a,
        maker,
        amount,
        decimals,
        Signer::from(&seeds),
    )
}

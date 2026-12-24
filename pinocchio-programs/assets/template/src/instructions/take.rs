use pinocchio::{
    cpi::{Seed, Signer},
    error::ProgramError,
    AccountView, ProgramResult,
};
use pinocchio_associated_token_account::instructions::CreateIdempotent;
use pinocchio_token::instructions::TransferChecked;

use crate::{
    checks,
    error::EscrowError,
    state::{Escrow, ESCROW_SEED},
};

/// Data: expected_receive u64 | min_amount_a u64
///
/// Accounts: taker (s,w), maker (w), escrow (w), mint_a, mint_b, vault (w),
/// taker_ata_a (w), taker_ata_b (w), maker_ata_b (w), system_program,
/// token_program, ata_program
pub fn take(accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [taker, maker, escrow, mint_a, mint_b, vault, taker_ata_a, taker_ata_b, maker_ata_b, system_program, token_program, ata_program] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // The taker states the terms they signed for. Without this a maker can
    // refund and re-make at a worse price before the take lands.
    let data: &[u8; 16] = data
        .try_into()
        .map_err(|_| ProgramError::InvalidInstructionData)?;
    let expected_receive: [u8; 8] = data[0..8].try_into().unwrap();
    let min_amount_a = u64::from_le_bytes(data[8..16].try_into().unwrap());

    checks::signer(taker)?;
    checks::address(system_program, &pinocchio_system::ID)?;
    checks::address(token_program, &pinocchio_token::ID)?;
    checks::address(ata_program, &pinocchio_associated_token_account::ID)?;

    // Copy out what is needed, so no borrow of `escrow` is live during CPIs.
    let (seed, bump, receive) = {
        let state = Escrow::load(escrow)?;
        if &state.maker != maker.address() {
            return Err(EscrowError::WrongEscrow.into());
        }
        if &state.mint_a != mint_a.address() || &state.mint_b != mint_b.address() {
            return Err(EscrowError::WrongMint.into());
        }
        if state.receive != expected_receive {
            return Err(EscrowError::TermsChanged.into());
        }
        (state.seed, state.bump, u64::from_le_bytes(state.receive))
    };
    // An account owned by this program with the right discriminator was
    // created by `make`, at the PDA of these fields. No re-derivation needed.

    let decimals_a = checks::mint(mint_a)?;
    let decimals_b = checks::mint(mint_b)?;
    checks::ata(vault, escrow.address(), mint_a.address())?;
    let amount_a = checks::token_account(vault, mint_a.address(), escrow.address())?;
    if amount_a < min_amount_a {
        return Err(EscrowError::TermsChanged.into());
    }
    // Where the maker gets paid must be theirs. The taker picks the rest.
    checks::ata(maker_ata_b, maker.address(), mint_b.address())?;

    CreateIdempotent {
        funding_account: taker,
        account: maker_ata_b,
        wallet: maker,
        mint: mint_b,
        system_program,
        token_program,
    }
    .invoke()?;

    TransferChecked::new(taker_ata_b, mint_b, maker_ata_b, taker, receive, decimals_b).invoke()?;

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
        taker_ata_a,
        maker,
        amount_a,
        decimals_a,
        Signer::from(&seeds),
    )
}

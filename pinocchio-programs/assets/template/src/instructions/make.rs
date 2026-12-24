use pinocchio::{
    cpi::{Seed, Signer},
    error::ProgramError,
    AccountView, Address, ProgramResult,
};
use pinocchio_associated_token_account::instructions::CreateIdempotent;
use pinocchio_system::instructions::CreateAccountAllowPrefund;
use pinocchio_token::instructions::TransferChecked;

use crate::{
    checks,
    error::EscrowError,
    state::{Escrow, ESCROW_SEED},
};

/// Data: seed u64 | receive u64 | amount u64
///
/// Accounts: maker (s,w), escrow (w), mint_a, mint_b, maker_ata_a (w),
/// vault (w), system_program, token_program, ata_program
pub fn make(accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [maker, escrow, mint_a, mint_b, maker_ata_a, vault, system_program, token_program, ata_program] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let data: &[u8; 24] = data
        .try_into()
        .map_err(|_| ProgramError::InvalidInstructionData)?;
    let seed: [u8; 8] = data[0..8].try_into().unwrap();
    let receive = u64::from_le_bytes(data[8..16].try_into().unwrap());
    let amount = u64::from_le_bytes(data[16..24].try_into().unwrap());
    if receive == 0 || amount == 0 {
        return Err(EscrowError::ZeroAmount.into());
    }

    checks::signer(maker)?;
    checks::writable(maker)?;
    checks::writable(escrow)?;
    checks::address(system_program, &pinocchio_system::ID)?;
    checks::address(token_program, &pinocchio_token::ID)?;
    checks::address(ata_program, &pinocchio_associated_token_account::ID)?;
    let decimals = checks::mint(mint_a)?;
    checks::mint(mint_b)?;

    // Canonical bump, found on chain once and then stored.
    let (expected, bump) = Address::derive_program_address(
        &[ESCROW_SEED, maker.address().as_array().as_slice(), seed.as_slice()],
        &crate::ID,
    )
    .ok_or(ProgramError::InvalidSeeds)?;
    checks::address(escrow, &expected)?;

    let bump_seed = [bump];
    let seeds = [
        Seed::from(ESCROW_SEED),
        Seed::from(maker.address().as_array()),
        Seed::from(&seed),
        Seed::from(&bump_seed),
    ];
    // Works even if someone pre-funded the address. Fails if already created.
    CreateAccountAllowPrefund::with_minimum_balance(
        maker,
        escrow,
        Escrow::LEN as u64,
        &crate::ID,
        None,
    )?
    .invoke_signed(&[Signer::from(&seeds)])?;

    {
        let mut state = Escrow::init_mut(escrow)?;
        state.discriminator = Escrow::DISCRIMINATOR;
        state.bump = bump;
        state.seed = seed;
        state.maker = *maker.address();
        state.mint_a = *mint_a.address();
        state.mint_b = *mint_b.address();
        state.receive = receive.to_le_bytes();
    } // RefMut dropped before the next CPI that touches `escrow`.

    // The ATA program checks that `vault` is the right address.
    CreateIdempotent {
        funding_account: maker,
        account: vault,
        wallet: escrow,
        mint: mint_a,
        system_program,
        token_program,
    }
    .invoke()?;

    // The token program checks source mint and authority.
    TransferChecked::new(maker_ata_a, mint_a, vault, maker, amount, decimals).invoke()
}

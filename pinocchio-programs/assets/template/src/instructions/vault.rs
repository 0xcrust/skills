//! Per-user SOL vault: a system-owned PDA with no data.
use pinocchio::{
    cpi::{Seed, Signer},
    error::ProgramError,
    AccountView, Address, ProgramResult,
};
use pinocchio_system::instructions::Transfer;

use crate::checks;

const VAULT_SEED: &[u8] = b"vault";

fn vault_bump(vault: &AccountView, owner: &AccountView) -> Result<u8, ProgramError> {
    let (expected, bump) = Address::derive_program_address(
        &[VAULT_SEED, owner.address().as_array().as_slice()],
        &crate::ID,
    )
    .ok_or(ProgramError::InvalidSeeds)?;
    checks::address(vault, &expected)?;
    Ok(bump)
}

fn amount(data: &[u8]) -> Result<u64, ProgramError> {
    let n = u64::from_le_bytes(
        data.try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    );
    if n == 0 {
        return Err(ProgramError::InvalidInstructionData);
    }
    Ok(n)
}

/// Accounts: owner (s,w), vault (w), system_program
pub fn deposit(accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [owner, vault, system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let lamports = amount(data)?;
    checks::signer(owner)?;
    checks::address(system_program, &pinocchio_system::ID)?;
    vault_bump(vault, owner)?;

    // The runtime rejects a result below the rent-exempt minimum.
    Transfer {
        from: owner,
        to: vault,
        lamports,
    }
    .invoke()
}

/// Accounts: owner (s,w), vault (w), system_program
pub fn withdraw(accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [owner, vault, system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let lamports = amount(data)?;
    checks::signer(owner)?;
    checks::address(system_program, &pinocchio_system::ID)?;
    let bump_seed = [vault_bump(vault, owner)?];
    let seeds = [
        Seed::from(VAULT_SEED),
        Seed::from(owner.address().as_array()),
        Seed::from(&bump_seed),
    ];
    // The vault is system-owned, so only the System program can debit it.
    Transfer {
        from: vault,
        to: owner,
        lamports,
    }
    .invoke_signed(&[Signer::from(&seeds)])
}

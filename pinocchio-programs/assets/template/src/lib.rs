//! Token escrow plus a SOL vault. Written for pinocchio 0.12.
#![no_std]

pub mod checks;
pub mod error;
pub mod instructions;
pub mod state;

use pinocchio::Address;

/// Replace with `solana address -k target/deploy/<name>-keypair.json`.
pub const ID: Address = Address::from_str_const("22222222222222222222222222222222222222222222");

#[cfg(not(feature = "no-entrypoint"))]
mod entrypoint {
    use pinocchio::{
        error::ProgramError, no_allocator, nostd_panic_handler, program_entrypoint, AccountView,
        Address, ProgramResult,
    };

    use crate::instructions::*;

    // The second argument caps how many accounts are parsed (Take needs 12).
    program_entrypoint!(process_instruction, 12);
    no_allocator!();
    nostd_panic_handler!();

    fn process_instruction(
        program_id: &Address,
        accounts: &mut [AccountView],
        data: &[u8],
    ) -> ProgramResult {
        if program_id != &crate::ID {
            return Err(ProgramError::IncorrectProgramId);
        }
        match data.split_first() {
            Some((0, rest)) => make(accounts, rest),
            Some((1, rest)) => take(accounts, rest),
            Some((2, rest)) => refund(accounts, rest),
            Some((3, rest)) => deposit(accounts, rest),
            Some((4, rest)) => withdraw(accounts, rest),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
}

---
name: pinocchio-programs
description: Write, review, port, test and optimize Solana programs with the Pinocchio library (pinocchio, pinocchio-system, pinocchio-token) - zero-copy, no_std, hand-written validation. Use whenever the user mentions Pinocchio, AccountView or AccountInfo in a no_std Solana program, lazy_program_entrypoint, no_allocator, p-token style programs, or wants a low-CU / small-binary native Solana program, including migrating from Anchor or solana-program, fixing Pinocchio compile errors, or auditing a Pinocchio program, even if they do not name a version.
---

# Pinocchio programs

Verified against pinocchio 0.12 (December 2026) by compiling and running code.

## First: pin the version

The API changed several times and most public examples are old. Read the
project's `Cargo.toml` before writing anything.

- Existing project: write for **its** version. Do not upgrade unasked. See the
  migration table in `references/api.md`.
- New project: `pinocchio = { version = "0.12", features = ["cpi"] }`,
  `pinocchio-system = "0.7"`, `pinocchio-token = "0.9"`,
  `pinocchio-associated-token-account = "0.6"`. MSRV 1.89.
- Seeing `AccountInfo` or `Pubkey` in an example means it predates 0.10.
  Translate it; do not paste it.
- Unsure of a signature? Read the crate source under `~/.cargo/registry/src/`.
  It is small and is the authority over blogs and this skill.

## Workflow

1. **Design accounts first.** For each instruction write a table: account,
   signer, writable, owner, address derivation, what proves it is the right one.
   An empty last column is a vulnerability.
2. Define state layouts and a discriminator per account type.
3. Start from `assets/template/` (tested escrow + SOL vault).
4. In each handler: destructure accounts, parse data, validate, then CPI, then
   write state (see CPI ordering in `references/security.md`).
5. Write one negative test per row of the security checklist, not only the
   happy path (`references/testing.md`).
6. Build, test, and review against `references/security.md` before calling it done.

## Skeleton

```rust
#![no_std]
use pinocchio::{error::ProgramError, no_allocator, nostd_panic_handler,
    program_entrypoint, AccountView, Address, ProgramResult};

pub const ID: Address = Address::from_str_const("...");

program_entrypoint!(process_instruction);
no_allocator!();
nostd_panic_handler!();

fn process_instruction(program_id: &Address, accounts: &mut [AccountView],
    data: &[u8]) -> ProgramResult {
    match data.split_first() {
        Some((0, rest)) => initialize(program_id, accounts, rest),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
```

`crate-type = ["cdylib", "lib"]`. Gate the entrypoint behind a `no-entrypoint`
feature if other crates will depend on the program.

## Rules that prevent most bugs

- **Pinocchio checks nothing for you.** Signer, owner, address, discriminator,
  length, program IDs: each is a line you write.
- Check `owned_by` before trusting any account data.
- `pinocchio_token`'s `from_account_view` accepts Token **and** Token-2022.
  Pin the owner if you only handle one.
- A token account needs both `mint()` and `owner()` checked; a vault also needs
  a fixed address (stored, or the derived ATA).
- Never invoke a program ID taken from the caller without comparing it.
- Use `CreateAccountAllowPrefund` for PDAs. Plain `CreateAccount` fails if
  anyone has sent the address one lamport.
- Drop `Ref`/`RefMut` before a CPI that touches that account.
- Parse integers with `from_le_bytes`. Cast to a struct only when it is
  `repr(C)`, alignment 1, padding-free, and length-checked.
- Use `checked_*` math (`u128` for products) and set `overflow-checks = true`.
- `unsafe` needs a `// SAFETY:` comment stating why it holds. Optimize only
  after measuring.

## References

| Read | When |
|---|---|
| `references/api.md` | entrypoints, accounts, borrows, PDAs, errors, sysvars, resize/close, migrating versions |
| `references/cpi.md` | System, Token, ATA, Token-2022, hand-written CPI, return data |
| `references/security.md` | before finishing any program; every review |
| `references/testing.md` | build, LiteSVM, deploy, IDL and clients |
| `references/advanced.md` | lazy entrypoint, CU/size tuning, routers, multisig, AMMs |
| `references/sources.md` | what each source is good for and its known problems |

When explaining to someone learning, give the reason behind each check: which
attack it stops.

# Core API (pinocchio 0.12)

Contents: features, entrypoints, AccountView, state, PDAs, errors, sysvars,
resize and close, logging, migration.

## Cargo features
| Feature | Gives |
|---|---|
| `cpi` | `pinocchio::cpi`, `pinocchio::instruction` |
| `account-resize` | `Resize` trait |
| `alloc` (default) | `entrypoint!`, heap allocator, slice CPI |

## Entrypoints
| Macro | Use |
|---|---|
| `entrypoint!(f)` | entrypoint + bump allocator + panic handler |
| `program_entrypoint!(f, N)` | entrypoint only; parses at most N accounts, **extra accounts are silently skipped** |
| `lazy_program_entrypoint!(f)` | parse accounts on demand |
| `entrypoint_with_r2!(f)` | reads the instruction data pointer from r2 (SIMD-0321); check the target cluster |

With `program_entrypoint!` add an allocator (`no_allocator!()` or
`default_allocator!()`) and a panic handler (`nostd_panic_handler!()` in
`#![no_std]` crates, `default_panic_handler!()` with std).

`f: fn(&Address, &mut [AccountView], &[u8]) -> ProgramResult`

Destructure with a slice pattern. `[a, b] = accounts` is exact;
`[a, b, rest @ ..]` allows more.

## AccountView
A pointer into the runtime's input buffer. Duplicate accounts in a transaction
point at the **same** memory.

- Identity: `address() -> &Address`, `owner() -> Address` (a copy), `owned_by(&id)`
- Flags: `is_signer()`, `is_writable()`, `executable()`
- Size: `data_len()`, `is_data_empty()`
- Lamports: `lamports()`, `set_lamports(x)` (needs `&mut`)
- Data: `try_borrow() -> Ref<[u8]>`, `try_borrow_mut() -> RefMut<[u8]>`
- Unchecked: `unsafe borrow_unchecked()`, `borrow_unchecked_mut()` skip the
  borrow flag. Sound only if no other live reference to that account exists,
  including through a duplicate.
- `assign(&owner)`, `close()`

## State
```rust
#[repr(C)]
pub struct Counter {
    pub discriminator: u8,
    pub bump: u8,
    pub authority: Address,   // alignment 1
    pub count: [u8; 8],       // not u64: keeps alignment 1
}
```
Load: owner, then length and discriminator, then `Ref::map` to `&Self`. See
`assets/template/src/state.rs`. Add `const` asserts on size and alignment.
For zero-copy with derived safety, `bytemuck::try_from_bytes` works too, but it
does not replace the owner or discriminator checks.

Variable-length data: fixed header holding a count, then a tail. Require
`tail.len() == count * ITEM` before slicing.

## Addresses and PDAs
```rust
const ID: Address = Address::from_str_const("...");
// search for the canonical bump (creation time)
let (addr, bump) = Address::derive_program_address(&[b"v", key.as_ref()], &ID)
    .ok_or(ProgramError::InvalidSeeds)?;
// bump already known and stored: one syscall, includes off-curve check
let addr = Address::create_program_address(&[b"v", key.as_ref(), &[bump]], &ID)?;
// cheapest: hash only, NO off-curve check
let addr = Address::derive_address(&[b"v", key.as_ref()], Some(bump), &ID);
```
`derive_program_address` and `derive_address` take a fixed-size array (`&[&[u8]; N]`).
Use `derive_address` only to re-check an address whose bump your program stored
itself. Never accept a caller's bump for a new account without comparing it to
the canonical one: other bumps give other valid addresses. `find_program_address`
also exists, but off chain it needs the `curve25519` feature.

Signing:
```rust
let b = [bump];
let seeds = [Seed::from(b"v"), Seed::from(key.as_array()), Seed::from(&b)];
let signer = Signer::from(&seeds);
```
`Seed` borrows. If `key` is `account.address()` and that account is later needed
as `&mut`, copy it first: `let key = *account.address();`.

## Errors
`pinocchio::error::ProgramError`. Custom codes: `ProgramError::Custom(n)` from a
`#[repr(u32)]` enum with `From`.

## Sysvars
```rust
use pinocchio::sysvars::{clock::Clock, rent::Rent, Sysvar};
let now = Clock::get()?.unix_timestamp;
let min = Rent::get()?.try_minimum_balance(len)?;
```
Also `sysvars::instructions` (introspection; check the sysvar's address) and
`slot_hashes`.

## Resize and close
`use pinocchio::Resize; account.resize(n)?;` (feature `account-resize`). Growth
is limited to 10,240 bytes per instruction, and you must fund the new rent.

Close: move all lamports out, then `close()`:
```rust
let total = dest.lamports().checked_add(acc.lamports())
    .ok_or(ProgramError::ArithmeticOverflow)?;
dest.set_lamports(total);
acc.set_lamports(0);
acc.close()?;
```
`dest` must be a different account from `acc`.

## Logging
`pinocchio_log::log!("amount {}", n);` works without a heap. Each log costs CU.

## Migration
| 0.8 / 0.9 | 0.10+ |
|---|---|
| `AccountInfo` | `AccountView` |
| `Pubkey` (`[u8; 32]`) | `Address` |
| `account.key()` | `account.address()` |
| `is_owned_by` | `owned_by` |
| `data_is_empty` | `is_data_empty` |
| `try_borrow_data` / `_mut_data` | `try_borrow` / `try_borrow_mut` |
| `borrow_mut_data_unchecked` | `borrow_unchecked_mut` |
| `program_error::ProgramError` | `error::ProgramError` |
| `instruction::{Seed, Signer}` | `cpi::{Seed, Signer}` |
| `pubkey::find_program_address` | `Address::find_program_address` |
| `realloc` | `resize` |

Later: handlers take `&mut [AccountView]` (0.11 code does), `owner()` returns a
value in 0.12, and `pinocchio-token` 0.9 builds instructions with `::new(..)`
where older releases used struct literals.

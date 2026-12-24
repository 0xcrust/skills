# Anchor v2 API Reference (signature level)

> Writing Anchor 1.x instead? Use [anchor-v1.md](anchor-v1.md); the two syntaxes are incompatible.

**Revision warning:** shapes below are for the `anchor-next` branch head (2026-12-01) unless marked *rc.4*; the published `2.0.0-rc.4` release differs in places (notably `CpiContext::<_, N>`, see [porting-anchor-v1-to-v2.md](porting-anchor-v1-to-v2.md#revision-notes-and-verification)). Check the project's pinned revision first. Derived from the `otter-sec/anchor` `anchor-next` branch source (`lang-v2`, `spl-v2`, `cli`, `tests-v2`, `bench`) in early Dec 2026. Use this file when you need the **exact call shape**. For concepts see [anchor-v2.md](anchor-v2.md). If something here does not compile against the user's pinned revision, trust the compiler and the user's `Cargo.lock` revision over this file. Contents: [Imports](#imports) · [Handlers and Context](#handlers-and-context) · [Account wrappers](#account-wrappers) · [Defining state](#defining-state) · [Sizing and init](#sizing-and-init) · [Pod types](#pod-types) · [Constraints](#constraints) · [Moving lamports](#moving-lamports) · [Sysvars and time](#sysvars-and-time) · [CPI](#cpi) · [Token CPI](#token-cpi) · [Errors](#errors) · [Events](#events) · [Borrow rules](#borrow-rules-what-the-compiler-does-not-catch) · [Generated client API](#generated-client-api) · [Cargo and scaffold](#cargo-and-scaffold) · [Compile and runtime errors](#compile-and-runtime-errors)

## Imports

`use anchor_lang::prelude::*;` brings in: `Account, BorshAccount, InterfaceAccount, Interface, Program, Signer, SystemAccount, Sysvar, UncheckedAccount, Slab (via accounts), Nested`, macros `account, program, declare_id, declare_program, error_code, event, emit, emit_cpi, event_cpi, constant, access_control, require, require_eq, require_neq, require_gt, require_gte, require_keys_eq, require_keys_neq, msg, pod_wrapper`, derives `Accounts, InitSpace, AnchorSerialize, AnchorDeserialize`, traits `Id, Owner, Discriminator, Space, Lamports, LamportsMutable, AccountClose, AnchorAccount, ToCpiHandle, ToCpiHandleMut, InstructionData, ToAccountMetas, Bumps, Event, AccountConstraint`, types `Context, CpiContext, CpiHandle, CpiHandleMut, Address, AccountView, Clock, Rent, ProgramError (= Error), Result, PodU16/32/64/128, PodI16/32/64/128, PodBool, PodVec`, programs `System, Token, Token2022`, functions `find_program_address, create_program_address, create_account, create_account_signed, sha256, sol_log_data`, module `system_program`, and `PinocchioSysvar` (the trait that gives `Clock::get()`).

Not in the prelude, import explicitly: `anchor_lang::accounts::{Slab, HeaderOnly}`, `anchor_lang::bytemuck`, `anchor_spl::{token::{self, TokenAccount, TokenCpiExt}, mint::{self, Mint}, associated_token, token_interface}`, `extern crate alloc; use alloc::vec::Vec` (for Borsh `Vec` fields/args), `pinocchio_system` (only for raw CPI).

Types are `Address` (not `Pubkey`) and `AccountView` (not `AccountInfo`). In host-side tests, `Pubkey` and `Address` are the same underlying type, so `payer.pubkey()` passes where `Address` is expected.

## Handlers and Context

```rust
#[program]
pub mod my_program {
    use super::*;
    pub fn ix_name(ctx: &mut Context<IxAccounts>, a: u64, b: [u8; 32]) -> Result<()> { ... Ok(()) }
}
```

- Handler first parameter is **`&mut Context<T>`** (v1 was `Context<T>`). Return type `Result<()>` (alias of `core::result::Result<(), ProgramError>`). Ignore an unused ctx as `_ctx`.
- `Context<'a, T>` fields: `ctx.program_id: &Address`, `ctx.accounts: T`, `ctx.bumps: T::Bumps`.
- `ctx.bumps.<field>`: `u8` for a PDA field; `Option<u8>` for an `Option<Account<..>>` PDA field. Only fields declared with `seeds` have an entry.
- `ctx.remaining_accounts() -> &[AccountView]` (takes `&mut self`; **not** a `Result`; slice lifetime is independent of the borrow of `ctx`, so you may use it while mutating `ctx.accounts`). Each element is a raw `AccountView`: `.address()`, `.is_signer()`, `.is_writable()`, `.lamports()`, `.owned_by(&Address)`, `.data_len()`.
- `ctx.remaining_cpi_handles_preserving_flags() -> Result<Vec<CpiHandle<'a>>>` forwards remaining accounts into a CPI; call `.into_readonly()` on handles that should be read-only.
- Instruction args: any type with wincode/borsh-wire encoding: integers, `bool`, `Address`, `[u8; N]`, fixed arrays, `Option<T>`, `String`/`alloc::vec::Vec<T>` (needs the `alloc` feature), your own structs/enums deriving `AnchorSerialize/AnchorDeserialize`; borrowed args like `&[u8]` are allowed.
- Args used in account constraints (seeds, realloc, space): declare `#[instruction(name: Type, ...)]` **above** `#[derive(Accounts)]`, listing a prefix of the handler args in order.
- Discriminators: default 8 bytes (`sha256("global:<fn>")[..8]`). `#[discrim = N]` (one byte) on every handler or none. `#[inline(always)]` is allowed on handlers.
- Guard before the handler: `#[access_control(MyAccounts::check(&ctx))]` above the `pub fn`; the function receives `&Context<T>` and returns `Result<()>`.
- Multi-file: `lib.rs` has `pub mod instructions; pub use instructions::*;` and handlers forward: `pub fn init(ctx: &mut Context<Init>) -> Result<()> { init::handler(ctx) }`. Every `#[derive(Accounts)]` struct must be reachable at the crate root (`pub use`) for the macros to resolve it.
- `#[constant] pub const SEED: &str = "anchor";` exports into the IDL.
- No `<'info>` lifetimes anywhere on Accounts structs or wrappers.

## Account wrappers

All wrappers: `.address() -> &Address` (inherent on Signer, UncheckedAccount, SystemAccount, Program, Slab/Account). `Signer`, `UncheckedAccount`, `SystemAccount` also `Deref` to `AccountView` and have `.account() -> &AccountView` (used as `*ctx.accounts.user.account()` to copy the `AccountView`, which is `Copy`).

| Type | Loads when | Notes |
|---|---|---|
| `Signer` | `is_signer`; with `mut` also checks writable (`ConstraintSigner`) | `ProgramError::MissingRequiredSignature` if not signed |
| `UncheckedAccount` | never fails | No owner/type check. Add `address`/`owner`/`seeds`/`constraint` |
| `SystemAccount` | owned by System Program | |
| `Program<T>` | `address == T::id()` (and executable under `guardrails`) | `T` is `System`, `Token`, `Token2022`, `AssociatedToken`, or your own `Id` type; `Program<Token>` implements `TokenCpiExt` |
| `Account<T>` = `Slab<T, HeaderOnly>` | owner == `T::OWNER`, discriminator, min length | Zero-copy. `Deref/DerefMut` to `T` (mutation needs `#[account(mut)]`, else panics) |
| `Slab<H, Item>` | as above + tail checks | `[disc][H][len:u32][pad to align(Item)][Item...]` |
| `BorshAccount<T>` | owner, discriminator, borsh deserialize | `Deref/DerefMut` to `T`; serializes on exit |
| `Option<A>` | absent = the **program id** passed as that account's address | `.as_ref()`/`.as_mut()` -> `Option<&A>`/`Option<&mut A>`; `ctx.bumps.x: Option<u8>` |
| `Nested<T>` | `T: Accounts` flattened inline | access fields as `ctx.accounts.nested.field` |
| `Sysvar<Clock>` / `Sysvar<Rent>` / `SysvarInstructions` | address equals sysvar id | rarely needed; prefer `Clock::get()?` |
| `InterfaceAccount<anchor_spl::token_interface::{Mint, TokenAccount}>` | owner is Token **or** Token-2022 | |

**`Account<T>` / `Slab` methods:** `address()`, `view() -> AccountView`, `current_space() -> usize`, `min_lamports() -> Result<u64>`, `top_up(payer: AccountView) -> Result<()>` (System transfer CPI of the rent shortfall; payer must have signed), `refund(recipient: AccountView) -> Result<()>` (direct lamport move of everything above rent-exempt; no CPI), `revalidate_after_cpi() -> Result<()>`. Static: `Slab::<H, I>::space_for(capacity: usize) -> usize`. Tail methods (only when `Item: Pod`, non-ZST): `len()`, `capacity()`, `is_empty()`, `is_full()`, `as_slice()`, `as_mut_slice()`, `iter()`, `iter_mut()`, `first()`, `last()`, `get(i)`, `get_mut(i)`, `try_push(v) -> Result<()>`, `pop() -> Option<Item>`, `truncate(n)`, `clear()`, `swap_remove(i) -> Item`, `resize_to_capacity(new_cap: u32) -> Result<()>`, indexing `acct[i]`. Rent is **not** adjusted by push/pop/resize: use `top_up`/`refund`.

**`BorshAccount<T>` methods:** `address()`, `release_borrow() -> Result<()>` (commit pending edits and drop the borrow guard), `reacquire_borrow_mut() -> Result<()>` (re-validate and re-deserialize after a CPI), `reacquire_guard_only()`.

**Manual close** (instead of `close = dest`): `use anchor_lang::prelude::*; ctx.accounts.thing.close(*ctx.accounts.receiver.account())?;` (trait `AccountClose`; `receiver` must be `mut`).

**Calling `Account<T>` fields:** `ctx.accounts.counter.count += 1;` works directly (DerefMut). `Address` comparisons: `a == b` or `anchor_lang::address_eq(&a, &b)`. Copy an address: `*ctx.accounts.user.address()`.

## Defining state

```rust
#[account]                       // zero-copy: repr(C), Pod, no padding
pub struct Counter { pub authority: Address, pub count: PodU64, pub bump: u8 }

#[account(borsh)]                // variable length
#[derive(InitSpace)]
pub struct Profile { pub owner: Address, #[max_len(32)] pub name: String, #[max_len(8)] pub tags: Vec<u8> }
```

Zero-copy rules (compile-time enforced):

- Fields must be `Pod`: integers, `[T; N]` of Pod, `Address`, `PodU*`/`PodI*`/`PodBool`/`PodVec<T, N>`, `#[pod_wrapper]` enums, other `Pod` structs. **No** `bool`, `String`, `Vec`, `Option`, enums with data.
- **No padding.** `repr(C)` inserts padding between fields of different alignment (e.g. `u8` then `u64`), and the macro rejects it ("account struct has padding bytes - reorder fields from largest to smallest alignment"). Either order fields large-to-small and add explicit `_pad: [u8; N]` to reach a multiple of the largest alignment, or use alignment-1 Pod wrappers (`PodU64`) and `Address` everywhere. Real examples: `{ admin: Address, bump: u8, _pad: [u8; 7] }` and `{ value: u64, bump: u8, _pad: [u8; 7] }`. When using explicit `_pad`, assign it to zero on init for deterministic bytes (`data._pad = [0; 7]`) if you read the raw bytes anywhere.
- Native `u64`/`i64` fields are allowed (they appear in the official examples: `ctx.accounts.counter.value += 1`); arithmetic on them is plain Rust. Overflow panics only if `overflow-checks = true` in the release profile (the scaffold sets it). Prefer `checked_add`.
- `#[account]` structs may not contain references or lifetimes.
- Foreign program account types (mirror of another program's layout) implement `Owner` + `Discriminator` + `bytemuck::Pod/Zeroable` by hand: `impl Owner for X { const OWNER: Address = other::ID; }`, `impl Discriminator for X { const DISCRIMINATOR: &'static [u8] = other::Y::DISCRIMINATOR; }`.

Zero-copy enum field: `#[pod_wrapper] #[derive(Copy, Clone, PartialEq, Eq, Debug)] #[repr(u8)] pub enum Status { Open = 0, Closed = 1 }` generates `PodStatus` (a `#[repr(transparent)]` wrapper over `u8`) with associated consts `PodStatus::Open` / `PodStatus::Closed`. Store `pub status: PodStatus` in the account; assign `acct.status = PodStatus::Open;` (or `Status::Open.into()`); compare `acct.status == Status::Open`. `==`, `!=` and `.into()` panic on an invalid byte; reading `.0` is the unvalidated escape hatch.

Borsh args/state containing `Vec`/`String` require `extern crate alloc; use alloc::vec::Vec;` and the `alloc` feature (default).

## Sizing and init

| Wrapper | `init` size |
|---|---|
| `Account<T>` | automatic (`8 + size_of::<T>()`); `space = N` may over-allocate but never under-allocate (`ConstraintSpace`) |
| `Slab<H, Item>` | `space = Slab::<H, Item>::space_for(capacity)` (e.g. `type Book = Slab<BookHeader, Order>;` then `space = Book::space_for(64)`) |
| `BorshAccount<T>` | `space = 8 + T::INIT_SPACE` with `#[derive(InitSpace)]`/`#[max_len(..)]`, or a manual number (`8` disc + borsh size) |

`<Account<T> as Space>::INIT_SPACE` is usable in tests to assert account length. Rent: `payer` is charged `rent_exempt_lamports(space)`. A zero-copy `init` zero-fills data then writes the discriminator. Initialization order is the field declaration order: a PDA `init` that uses `payer` needs `payer: Signer` with `#[account(mut)]` declared (anywhere in the struct; payer need not come first for `init`, but constraints that read a sibling account's data need that sibling earlier).

Keypair-created accounts (non-PDA): `#[account(init, payer = payer)] pub counter: Account<Counter>` with **no seeds**; the new account's keypair must co-sign the transaction (tests: `&[&payer, &counter]`). This is the scaffold's counter.

## Pod types

- Integer wrappers: `PodU16, PodU32, PodU64, PodU128, PodI16, PodI32, PodI64, PodI128` (little-endian byte arrays, alignment 1). Create: `PodU64::from(5u64)`; read `.get() -> u64`; `.is_zero()`. Methods: `checked_add/sub/mul/div(self, rhs: impl Into<Self>) -> Option<Self>`, `saturating_add/sub/mul`. Operators `+ - * / %` with the native type or the same Pod type (these panic on overflow when overflow checks are on; use `checked_*` for untrusted input). Comparison and `Ord` work between Pod values. `u8`/`i8` have no wrapper (use native). `PodBool`: `PodBool::from(true)`, `.get() -> bool`.
- `PodVec<T, MAX>` (`T` alignment 1, `MAX <= 65_535`): `[len: u16 LE][T; MAX]`. Methods: `len, is_empty, is_full, capacity()`, `as_slice, as_mut_slice, iter, iter_mut, first, last, get(i), get_mut(i)`, `try_push(v) -> Result<(), CapacityError>`, `push(v)` (panics when full), `pop`, `clear`, `truncate(n)`, `try_extend_from_slice(&[T])`, `extend_from_slice`, `set_from_slice(&[T])`, `validate() -> Result<(), CapacityError>`, `try_as_slice/try_get/try_pop` (non-panicking when the stored `len > MAX`), indexing. `PodVec<u8, 32>` is the idiomatic bounded string/label; `PodVec<Address, 10>` a bounded key list. Call `.validate()?` on untrusted data once before using panicking accessors.
- Define your own Pod struct for items/tails: `#[repr(C)] #[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)] pub struct Entry { pub value: u64 }` (add `bytemuck = { version = "1", features = ["derive"] }` to Cargo.toml).

## Constraints

Syntax: `#[account(<constraints>)]` on a field of a `#[derive(Accounts)]` struct, comma separated. Evaluated per field in declaration order. A custom error is attached with `@`.

| Constraint | Form | Failure |
|---|---|---|
| mutable | `mut` | `ConstraintMut` (2000) when the meta is read-only (also a panic message when mutating through a read-only load) |
| signer | `signer` (on `UncheckedAccount`); `Signer` type | `MissingRequiredSignature` |
| create | `init, payer = p` (+ `space = n` when needed, + `seeds`/`bump`) | creation errors / account exists |
| create if absent | `init_if_needed, payer = p, ...` | |
| pre-zeroed | `zeroed` | `ConstraintZero` |
| PDA | `seeds = [b"tag", user.address().as_ref(), &id.to_le_bytes()], bump` or `bump = acct.bump` | `InvalidSeeds` |
| foreign PDA | `seeds = [...], bump, seeds::program = other_program_address_expr` | |
| address | `address = expr` or `address = expr @ MyErr::X` (RHS is `Into<Address>`: `Address`, `&Address`, `[u8; 32]`) | `ConstraintAddress` (2012) |
| owner | `owner = System::id()` (any `Address` expr), `@ Err` ok | `IllegalOwner`/custom |
| executable | `executable` | `ConstraintExecutable` (2007) |
| boolean | `constraint = a.address() != b.address()` ; `@ MyErr::Bad`; also `constraint(expr @ Err)` form, repeatable | `ConstraintRaw` (2003) |
| relation | `has_one = authority` (deprecated, emits a warning) -> prefer `address = parent.authority` on the *sibling* (declare parent first) | `ConstraintHasOne` (2001) |
| close | `close = receiver` (receiver `mut`) | `ConstraintClose` (2011) |
| realloc | `realloc = expr, realloc_payer = p, realloc_zero = bool` (Borsh/`Slab`) | |
| dup opt-out | *none*: `dup` / `unsafe(dup)` is a **compile error** (verified in source) | see Duplicate accounts below |
| token | `token::mint = mint`, `token::authority = auth`, `token::token_program = tp` (on `Account<TokenAccount>`/`InterfaceAccount`) | `InvalidAccountData` / `IllegalOwner` |
| mint | `mint::decimals = n`, `mint::authority = a`, `mint::freeze_authority = f`, `mint::token_program = tp` | |
| ATA | `associated_token::mint = m`, `associated_token::authority = w` | |

Behaviors worth knowing:

- Owner/discriminator checks happen in the account *load*, before derive constraints. A mismatch surfaces as `IllegalOwner`/`UninitializedAccount`, **not** a user `@ Err` on `owner =`. To get a custom error, load as `UncheckedAccount` and use `owner = ... @ Err`.
- **Duplicate accounts:** there is no derive-level duplicate check. Data wrappers (`Account<T>`, `BorshAccount<T>`, `InterfaceAccount<T>`) take a runtime borrow when they load, so two mutable fields over one account fail with `AccountBorrowFailed`, as does one `mut` plus one read-only; two read-only data fields may share. `Signer`, `SystemAccount`, `UncheckedAccount`, `Program<T>` hold no borrow and **may alias freely**: add `constraint = a.address() != b.address()` where roles must differ. To alias data fields on purpose, declare the second as `#[account(mut)] UncheckedAccount` and `load_mut` it by hand (re-check its constraints yourself).
- An `init` field must have its `payer` and `system_program: Program<System>` (and for SPL init, `token_program: Program<Token>`) in the struct.
- Relationship checks between sibling accounts need the referenced sibling declared **earlier** in the struct (`config` before `admin` in `address = config.admin`).
- `seeds = [...]` expressions may reference earlier accounts (`.address().as_ref()`), literals, consts, instruction args (after `#[instruction(..)]`), and account data (`counter.bump`).
- Custom namespaced constraints: implement `AccountConstraint<Account<T>>` for a marker type with `type Value`, optionally overriding `init`, `check`, `update`, `exit`; use as `#[account(my_ns::my_key = value)]`, `update(my_ns::key = value)`.

## Moving lamports

| Goal | Code |
|---|---|
| User -> any account | System transfer CPI (see [CPI](#cpi)) |
| **Program-owned** account -> any account (no CPI) | `ctx.accounts.vault.sub_lamports(x)?; ctx.accounts.user.add_lamports(x)?;` (trait `Lamports`; both accounts `mut`; source must be owned by your program; totals must balance) |
| Same, on raw views (as in bench vault) | `let mut v = *ctx.accounts.vault.account(); v.set_lamports(v.lamports() - amt);` (no checks; only for program-owned accounts) |
| PDA that is **System-owned** (`SystemAccount`) -> any account | System transfer CPI **signed with the PDA seeds** |
| Top up rent for a resized account | `ctx.accounts.acct.top_up(*ctx.accounts.payer.account())?` (payer must be a signer; `acct` must be `mut`) |
| Close a program account | `close = receiver` or `.close(*receiver.account())` |

Do not use `sub_lamports` on System-owned vaults: only the owner program can debit lamports.

## Sysvars and time

```rust
let clock = Clock::get()?;            // Clock and the `Sysvar` trait (as PinocchioSysvar) come from the prelude
let now: i64 = clock.unix_timestamp;  // also .slot, .epoch
let rent_min = anchor_lang::cpi::rent_exempt_lamports(space)?;   // or account.min_lamports()
```

`Sysvar<Clock>` as an account field is also supported but not required.

## CPI

**Typed context.** *rc.4:* `CpiContext::<_, N>::new(program: &Address, accounts)` where `N` = number of accounts the CPI passes (struct fields + remaining accounts; too small fails at runtime with `InvalidArgument`); `System` `Transfer` is `N = 2`. *Branch head:* `CpiContext::new(program: &Address, accounts)` with no `N`. Same split for `new_with_signer`. Everything below shows the head form; add `::<_, N>` on rc.4. Common API: `CpiContext::new(program: &Address, accounts) -> CpiContext`, `.with_signer(&[&[&[u8]]])`, `CpiContext::new_with_signer(program, accounts, signer_seeds)`, `.with_remaining_accounts(impl Into<Vec<CpiHandle>>)`. Account structs hold `CpiHandle` (read-only) / `CpiHandleMut` (writable) obtained from `account.cpi_handle()` / `account.cpi_handle_mut()` or the trait forms `to_cpi_handle()` / `to_cpi_handle_mut()` (panics if the account was loaded read-only). A field marked `#[signer]` in the CPI accounts struct is sent as a signer.

**System Program** (`anchor_lang::system_program`): `transfer(ctx, lamports)` with `Transfer { from: CpiHandleMut /*signer*/, to: CpiHandleMut }`; `create_account(ctx, lamports, space, owner)` (`CreateAccount { from, to }`); `allocate(ctx, space)`; `assign(ctx, &owner)`; plus `*_with_seed` and nonce variants. Raw helpers in the prelude: `create_account(payer: AccountView, target: AccountView, space: usize, owner: &Address)`, `create_account_signed(payer, target, space, owner, seeds_with_bump)`.

```rust
use anchor_lang::system_program;

// user -> vault (user signs the outer transaction)
system_program::transfer(
    CpiContext::new(
        ctx.accounts.system_program.address(),
        system_program::Transfer {
            from: ctx.accounts.user.cpi_handle_mut(),
            to:   ctx.accounts.vault.cpi_handle_mut(),
        },
    ),
    amount,
)?;

// PDA (SystemAccount) -> user, signed by program: seeds must include the bump
let seeds: &[&[&[u8]]] = &[&[b"vault", ctx.accounts.user.address().as_ref(), &[ctx.bumps.vault]]];
system_program::transfer(
    CpiContext::new(
        ctx.accounts.system_program.address(),
        system_program::Transfer {
            from: ctx.accounts.vault.cpi_handle_mut(),
            to:   ctx.accounts.user.cpi_handle_mut(),
        },
    )
    .with_signer(seeds),
    amount,
)?;
```

Lifetime note: the signer-seeds slice must outlive the `CpiContext`; keep it in a `let` before building the context (and let temporary extension keep `&[bump]` alive).

**Calling another Anchor v2 program.** The callee crate exposes `#[program]` with features `no-entrypoint = []`, `cpi = ["no-entrypoint"]`; the caller depends on it with `features = ["cpi"]`. Generated: `callee::cpi::accounts::<AccountsStruct> { field: handle, ... }` and `callee::cpi::<ix_name>(cpi_ctx, args...) -> Result<()>`. Zero-account instructions: `callee::cpi::accounts::Empty::new()`.

```rust
let cpi_accounts = callee::cpi::accounts::SetData {
    data: ctx.accounts.callee_data.cpi_handle_mut(),
    authority: ctx.accounts.authority.cpi_handle(),
};
let cpi_ctx = CpiContext::new(ctx.accounts.callee_program.address(), cpi_accounts);
callee::cpi::set_data(cpi_ctx, value)?;
```

Pin the callee: in the accounts struct use `pub callee_program: Program<CalleeId>` (define `Id` for it) or constrain `#[account(address = callee::ID)] pub callee_program: UncheckedAccount`. The callee's accounts may be typed with a local mirror of its state (see Foreign types above).

**Raw pinocchio CPI** (when no wrapper exists): `pinocchio_system::instructions::Transfer { from: ctx.accounts.user.account(), to: ctx.accounts.vault.account(), lamports }.invoke()?` and `.invoke_signed(&[pinocchio::cpi::Signer::from(&[Seed::from(b"vault" as &[u8]), Seed::from(addr.as_ref()), Seed::from(&bump_bytes as &[u8])])])`. Add `pinocchio-system` to Cargo.toml. Prefer the typed wrappers.

## Token CPI

```rust
use anchor_spl::{mint::Mint, token::{TokenAccount, TokenCpiExt}};

#[derive(Accounts)]
pub struct Move {
    #[account(mut, token::mint = mint, token::authority = owner)] pub from: Account<TokenAccount>,
    pub mint: Account<Mint>,
    #[account(mut, token::mint = mint)] pub to: Account<TokenAccount>,
    pub owner: Signer,
    pub token_program: Program<Token>,
}

// handler: signer_seeds `&[]` when the authority signed the transaction
ctx.accounts.token_program.transfer_checked(
    &mut ctx.accounts.from, &ctx.accounts.mint, &mut ctx.accounts.to,
    &ctx.accounts.owner, &[], amount, decimals,
)?;
```

`TokenCpiExt` methods on `Program<Token>` (Token-2022 compatible for base instructions); all return `Result<(), ProgramError>`; argument order is fixed, `signer_seeds: &[&[&[u8]]]` replaces the authority's transaction signature when the authority is a PDA:

| Method | Args after `&self` |
|---|---|
| `transfer` | `&mut from, &mut to, &authority, signer_seeds, amount` |
| `transfer_checked` | `&mut from, &mint, &mut to, &authority, signer_seeds, amount, decimals` |
| `mint_to` | `&mut mint, &mut to, &authority, signer_seeds, amount` |
| `mint_to_checked` | `&mut mint, &mut to, &authority, signer_seeds, amount, decimals` |
| `burn` | `&mut from, &mut mint, &authority, signer_seeds, amount` |
| `burn_checked` | `... , amount, decimals` |
| `approve` | `&mut source, &delegate, &authority, signer_seeds, amount` |
| `approve_checked` | `&mut source, &mint, &delegate, &authority, signer_seeds, amount, decimals` |
| `revoke` | `&mut source, &authority, signer_seeds` |
| `close_account` | `&mut account, &mut destination, &authority, signer_seeds` |
| `freeze_account` / `thaw_account` | `&mut account, &mint, &authority, signer_seeds` |
| `set_authority` | `&mut account_or_mint, &current_authority, signer_seeds, AuthorityType, Option<Address>` (`token::spl_token::instruction::AuthorityType::{MintTokens, FreezeAccount, AccountOwner, CloseAccount}`) |

PDA-authority example (authority PDA `["vault-authority", mint]`, an `UncheckedAccount` constrained with `seeds`):

```rust
#[account(seeds = [b"vault-authority", mint.address().as_ref()], bump)]
pub vault_authority: UncheckedAccount,

let bump = [ctx.bumps.vault_authority];
let seeds = [b"vault-authority".as_ref(), ctx.accounts.mint.address().as_ref(), &bump];
let signer_seeds = &[&seeds[..]];
ctx.accounts.token_program.transfer_checked(
    &mut ctx.accounts.vault, &ctx.accounts.mint, &mut ctx.accounts.user_ata,
    &ctx.accounts.vault_authority, signer_seeds, amount, ctx.accounts.mint.decimals(),
)?;
```

Free-function forms also exist (`anchor_spl::token::transfer_checked(CpiContext<TransferChecked>, amount, decimals)` with `token::TransferChecked { from, mint, to, authority }` handles) and `anchor_spl::associated_token::{create, create_idempotent}(CpiContext<Create>)` with `Create { payer, associated_token, authority, mint, system_program, token_program }` (all `CpiHandle[Mut]`; payer is a signer, `associated_token` writable).

**Token state accessors** (`anchor_spl::{token::TokenAccount, mint::Mint}`; read through `&*ctx.accounts.x`): `TokenAccount`: `mint() -> &Address`, `owner() -> &Address` (the token authority), `amount() -> u64`, `delegated_amount()`, `has_delegate()`, `delegate() -> Option<&Address>`, `state() -> u8`, `is_native()`, `native_amount()`, `has_close_authority()`, `close_authority()`, `is_initialized()`, `is_frozen()`. `Mint`: `supply() -> u64`, `decimals() -> u8`, `has_mint_authority()`, `mint_authority() -> Option<&Address>`, `is_initialized()`, `has_freeze_authority()`, `freeze_authority() -> Option<&Address>`. `get_associated_token_address(&wallet, &mint) -> Address`. Token-2022 flows: `InterfaceAccount<anchor_spl::token_interface::{Mint, TokenAccount}>` with `Interface<TokenInterface>`/token-program account; extension readers in `anchor_spl::extensions`.

Init forms:

```rust
#[account(init, payer = payer, mint::decimals = 6, mint::authority = authority)]                       pub mint: Account<Mint>,
#[account(init, payer = payer, token::mint = mint, token::authority = owner)]                        pub ta: Account<TokenAccount>,
#[account(init, payer = payer, associated_token::mint = mint, associated_token::authority = owner)] pub ata: Account<TokenAccount>,
// PDA token account / mint: add `seeds = [...], bump`
// required companions: token_program: Program<Token>, system_program: Program<System>, associated_token_program: Program<AssociatedToken> (for ATA)
```

## Errors

- Your errors: `#[error_code] pub enum MyError { #[msg("text")] Variant, ... }` -> `ProgramError::Custom(6000 + index)`; `#[error_code(offset = N)]` changes the base. Return `Err(MyError::Variant.into())` or `return err!(MyError::Variant)` only with the `compat` feature; the portable forms are `Err(MyError::X.into())`, `.ok_or(MyError::X)?`, `require!(cond, MyError::X)`.
- A user enum named `ErrorCode` shadows the prelude's framework `ErrorCode`; this works but name yours distinctly (`VaultError`) to avoid confusion.
- `require!(cond)` / `require!(cond, Err)`, `require_eq!(a, b[, Err])`, `require_neq!`, `require_gt!`, `require_gte!`, `require_keys_eq!(a, b[, Err])`, `require_keys_neq!`. `Err` can be your enum variant or a `ProgramError`/`ErrorCode::X`. Framework errors without a custom error: `require!` -> Custom(2500), `require_eq!` -> 2501, `require_keys_eq!` -> 2502, `require_neq!` -> 2503, `require_keys_neq!` -> 2504, `require_gt!` -> 2505, `require_gte!` -> 2506.
- Framework constraint error codes: `ConstraintMut` 2000, `ConstraintHasOne` 2001, `ConstraintRaw` 2003, `ConstraintRentExempt` 2005, `ConstraintExecutable` 2007, `ConstraintClose` 2011, `ConstraintAddress` 2012, `ConstraintZero` 2013, `ConstraintSpace` 2019, `ConstraintAccountIsNone` 2020, heap alloc failure 4104. Mapped to native errors: signer -> `MissingRequiredSignature`, seeds -> `InvalidSeeds`, owner -> `IllegalOwner`, deserialize -> `InvalidInstructionData`, too few accounts -> `NotEnoughAccountKeys`, uninitialized -> `UninitializedAccount`.
- Propagating `?` works on `ProgramError`; `Option::ok_or(MyError::X)?` works because `#[error_code]` implements `Into<ProgramError>`.

## Events

```rust
#[event] pub struct Deposited { pub who: Address, pub amount: u64 }       // wincode: supports String/Vec/Option
emit!(Deposited { who: *ctx.accounts.user.address(), amount });

#[event(bytemuck)] #[repr(C)] pub struct Tick { pub slot: u64 }           // Pod-only, no padding, cheapest

#[event_cpi] #[derive(Accounts)] pub struct Trade { ... }                  // adds event_authority + program accounts
emit_cpi!(TradeEvt { ... });                                               // inside a handler of that struct
```

`emit_cpi!` requires `#[event_cpi]` (placed **above** `#[derive(Accounts)]`) on the instruction's accounts struct and uses the variable named `ctx` in scope.

## Generated client API

With crate name `my_program` (the `#[program] mod` name):

- `my_program::instruction::<PascalIx> { args... }` implements `InstructionData`: `.data() -> Vec<u8>`; `.to_instruction(accounts)` builds a full `Instruction` (program id, metas, data) from an accounts value.
- `my_program::accounts::<AccountsStruct> { every field: Address }` implements `ToAccountMetas`: `.to_account_metas(None)`. Optional account: `None` becomes the program-id sentinel.
- `my_program::accounts::<AccountsStruct>Resolved { only non-derivable fields }`: the builder derives PDAs (literal/array-form seeds), known programs (System, Token, AssociatedToken), and sysvars. Typical: `accounts::DepositResolved { depositor: payer.pubkey() }`. Fields that cannot be derived (signers, arbitrary accounts, PDAs with expression-form seeds or untrusted `bump = expr`) stay required.
- `my_program::accounts::<AccountsStruct>::find_<field>_address(&seed_inputs...) -> (Address, u8)` derives the PDA the same way the program does (seed inputs are the dynamic parts only).
- `my_program::id()` / `my_program::ID`; `my_program::<Account>::DISCRIMINATOR`; account types are usable for `bytemuck::from_bytes::<T>(&data[8..])`.
- Test-side imports: `anchor_v2_testing::{Keypair, Message, Signer, VersionedMessage, VersionedTransaction, svm}` and `anchor_lang::{Id, InstructionData, ToAccountMetas, Space, bytemuck, programs::System}`.

## Cargo and scaffold

`anchor init <name>` (default `--template multiple --test-template litesvm`; the 1.2 CLI also takes `--anchor-version v1|v2`, default v1, and so does `anchor new`) produces the following on the **branch head** (git dependencies). For the rc.4 release use the crates.io manifest in [SKILL.md](../SKILL.md#project-setup) (`anchor-lang = "2.0.0-rc.4"`, direct `wincode`, `anchor-v2-testing` pinned by `rev`).

```toml
# workspace Cargo.toml
[workspace]
members = ["programs/*"]
resolver = "3"
[workspace.package]
edition = "2021"
rust-version = "<MSRV from the CLI>"
[profile.release]
overflow-checks = true
lto = "fat"
codegen-units = 1
[profile.release.build-override]
opt-level = 3
incremental = false
codegen-units = 1
```

```toml
# programs/<name>/Cargo.toml
[package]
name = "<name>"
version = "0.1.0"
description = "Created with Anchor"
edition.workspace = true
rust-version.workspace = true

[lib]
crate-type = ["cdylib", "lib"]
name = "<name_snake>"

[features]
default = []
cpi = ["no-entrypoint"]
no-entrypoint = []
no-log-ix-name = []
idl-build = []
profile = ["anchor-v2-testing/profile"]

[dependencies]
anchor-lang = { git = "https://github.com/otter-sec/anchor.git", branch = "anchor-next" }
solana-program-log = { version = "1.2.0", features = ["macro"] }

[dev-dependencies]
anchor-v2-testing = { git = "https://github.com/otter-sec/anchor.git", branch = "anchor-next" }

[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(target_os, values("solana"))'] }
```

Add `anchor-spl = { git = "...", branch = "anchor-next" }` for tokens (feature `metadata` for Metaplex), `bytemuck = { version = "1", features = ["derive"] }` for custom Pod structs, and `[features] idl-build = ["anchor-lang/idl-build", "anchor-spl/idl-build"]`-style forwarding if the template/compiler asks for it. A program that other programs CPI into must keep the `no-entrypoint`/`cpi` features.

Scaffold single-file program (shape to imitate):

```rust
use anchor_lang::prelude::*;
declare_id!("<id>");

#[program]
pub mod my_program {
    use super::*;
    pub fn initialize(ctx: &mut Context<Initialize>) -> Result<()> {
        ctx.accounts.counter.count = 0;
        ctx.accounts.counter.authority = *ctx.accounts.payer.address();
        msg!("Counter initialized");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {
    #[account(mut)] pub payer: Signer,
    #[account(init, payer = payer)] pub counter: Account<Counter>,   // keypair account: it must sign
    pub system_program: Program<System>,
}

#[account]
pub struct Counter { pub count: u64, pub authority: Address }
```

Scaffold LiteSVM test:

```rust
use {
    anchor_lang::{accounts::Account, bytemuck, programs::System, Id, Space},
    anchor_v2_testing::{Keypair, Message, Signer, VersionedMessage, VersionedTransaction},
};

#[test]
fn test_initialize() {
    let program_id = my_program::id();
    let payer = Keypair::new();
    let counter = Keypair::new();

    let mut svm = anchor_v2_testing::svm();
    svm.add_program(program_id, include_bytes!("../../../target/deploy/my_program.so")).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let ix = my_program::instruction::Initialize {}.to_instruction(my_program::accounts::Initialize {
        payer: payer.pubkey(),
        counter: counter.pubkey(),
        system_program: System::id(),
    });
    let bh = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &bh);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer, &counter]).unwrap();
    let res = svm.send_transaction(tx);
    assert!(res.is_ok(), "send_transaction failed: {:?}", res);

    let acct = svm.get_account(&counter.pubkey()).expect("counter account");
    assert_eq!(acct.data.len(), <Account<my_program::state::Counter> as Space>::INIT_SPACE);
    let state: &my_program::state::Counter = bytemuck::from_bytes(&acct.data[8..]);
    assert_eq!(state.count, 0);
}
```

## Borrow rules (what the compiler does not catch)

Account wrappers register runtime borrows on the account's data. Rules that matter when writing handlers (details and rationale in [porting-anchor-v1-to-v2.md](porting-anchor-v1-to-v2.md#borrows-across-cpis-are-what-tests-catch-and-the-compiler-does-not)):

- A `mut` data account holds an exclusive borrow: any `try_borrow()` on it fails. Options: use anchor-spl's `get_extension::<T>()` (Token-2022 fixed-size extensions), drop `mut` if not written, or declare the field `#[account(mut)] UncheckedAccount` and `InterfaceAccount::<Mint>::load(*ctx.accounts.f.account())?` by hand (shared borrow; drop it before the CPI).
- `BorshAccount` that signs a CPI: `release_borrow()` before, `reacquire_borrow_mut()` after, on the same branch, before the handler ends. Copy seed inputs (bump, keys) out first.
- Read-only CPI slots: use the wrapper's own `cpi_handle()` (callable repeatedly). One account in a writable slot **and** a read-only slot: `let m = acct.cpi_handle_mut(); let ro = m.into_readonly();` and take the writable handle last.
- Loading an account from `remaining_accounts` for writing: `BorshAccount::<T>::load_mut(*view)?` ... `x.exit()?` (no args). There is no `Account::try_from`. Remaining accounts are `&[AccountView]`; `.to_vec()` before building `CpiHandleMut::writable(&mut view)`.
- `Account<T>` / `InterfaceAccount<T>` are views into the input buffer: no `Box<Account<..>>`.

## Compile and runtime errors

| Symptom | Cause | Fix |
|---|---|---|
| "account struct has padding bytes - reorder fields..." | `repr(C)` padding between fields | Order large to small, add explicit `_pad: [u8; N]`, or use `PodU64`/`Address` |
| `the trait bound X: Pod is not satisfied` on a state field | `bool`, `Option`, `String`, `Vec`, or an enum in a zero-copy struct | `PodBool`, `PodVec<T, N>`, `#[pod_wrapper]` enum, or switch to `#[account(borsh)]` + `BorshAccount` |
| "method not found ... try_push/len/as_slice" on an account | Called a tail method on `Account<T>` | Use `Slab<H, Item>` |
| Panic "Tried to mutate `Slab<H, T>` through a read-only load. Add `#[account(mut)]`" | Mutating a field without `mut` | Add `mut` to the account |
| Panic "account borrow released" | Read/write a `BorshAccount` after `cpi_handle_mut()`/`release_borrow()` | `reacquire_borrow_mut()?` |
| `expected ... Context<T>` / lifetime errors | v1 syntax (`Context<T>`, `'info`) | `&mut Context<T>`, remove lifetimes |
| `no method named key` | v1 API | `.address()` |
| `Pubkey` not found | v1 type | `Address` |
| `to_account_info` not found | v1 CPI API | `.cpi_handle()` / `.cpi_handle_mut()` |
| `Context` has no field accounts mutable / borrow errors using `ctx.accounts.a` and `ctx.accounts.b` | Two simultaneous `&mut` to wrapper fields | Borrow fields separately; copy needed addresses first (`let a = *ctx.accounts.x.address();`) |
| `ConstraintSpace` (2019) at init | `space` smaller than required | Remove `space` for `Account<T>` or enlarge |
| `ConstraintMut` (2000) | Account passed read-only by client, or missing `#[account(mut)]` | Mark writable in tx / struct |
| `IllegalOwner` | Account owned by the wrong program (or a closed/uninitialized slot) | Verify the client passes the right account; check seeds/program id |
| `UninitializedAccount` | Loading before `init` | Initialize first |
| `InvalidSeeds` | Client derived a different PDA (seed order/bytes/endianness) or stored bump wrong | Use the generated `find_<field>_address`; use `u64::to_le_bytes` consistently |
| `MissingRequiredSignature` | Signer not on the transaction (or keypair account not co-signing `init`) | Add the signer; sign with the new account's keypair for non-PDA `init` |
| `AccountBorrowFailed` at load or at a CPI | Same account in two data-wrapper fields (mut+mut or mut+read-only); a live data borrow while the account signs/is written in a CPI; read-only `Account<T>` passed as writable in a CPI | Pass distinct accounts; `release_borrow()`/`reacquire_borrow_mut()` around the CPI (Borsh); mark the field `mut` |
| `account borrow released (closed)` panic | Used a `BorshAccount` after `release_borrow()` without reacquiring (or the handler ended while released) | `reacquire_borrow_mut()` on the same branch before the handler ends |
| `InvalidArgument` from a CPI | rc.4: `N` in `CpiContext::<_, N>` smaller than the account count; or handles not matching the callee's metas positionally; or SPL `init` missing `token::token_program` on an `Interface` | Size `N` = fields + remaining; match handles to metas; name the token program |
| `ProgramLoad("Entrypoint out of bounds")` | `no-entrypoint` feature unified into the program's own `.so` (workspace build with a sibling depending on it via `cpi`), or `#[program(interface ..)]` used as an executable | Build with `anchor build` (per program); see [porting-anchor-v1-to-v2.md](porting-anchor-v1-to-v2.md) |
| `cpi_handle_mut called on a read-only account` (shows as `ProgramFailedToComplete`) | `cpi_handle_mut()` on a field not declared `mut` | Add `#[account(mut)]` |
| `the trait bound ... SchemaRead/SchemaWrite` | Two `wincode` versions in the graph | Add `wincode` directly and align it with anchor-lang's version |
| `InvalidInstructionData` | Args did not deserialize / wrong discriminator / extra bytes | Rebuild instruction with generated `instruction::*` |
| Macro error about unresolved accounts struct | Struct not exported at crate root in multi-file layout | `pub use instructions::*;` |
| IDL build failure for a type | Type not `AnchorSerialize`/not in scope for idl-build | Derive/import; check `idl-build` feature wiring |
| `cargo build-sbf` not found / platform-tools mismatch | Toolchain | Check `solana --version` (Agave >= 4.0 for `--arch v3`) and `anchor build` output |

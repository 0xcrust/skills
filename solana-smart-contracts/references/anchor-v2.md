# Anchor v2 Reference

Source: v2.anchor-lang.com docs plus the `anchor-next` source (2.0 alpha/rc, Dec 2026). For exact call shapes and method signatures read [anchor-v2-api.md](anchor-v2-api.md) first; this file explains behavior. Verify details against the pinned revision; APIs move between commits. Contents: [Under the hood](#under-the-hood) · [Program structure](#program-structure) · [Account types](#account-types) · [Constraints](#constraints) · [PDAs](#pdas) · [CPI](#cpi) · [After a CPI](#after-a-cpi) · [Tokens](#tokens) · [Errors](#errors) · [Events](#events) · [IDL and clients](#idl-and-clients) · [CLI and config](#cli-and-config) · [Feature flags](#feature-flags) · [Performance hatches](#performance-hatches) · [v1-to-v2 pitfalls](#v1-to-v2-pitfalls) (full porting guide: [porting-anchor-v1-to-v2.md](porting-anchor-v1-to-v2.md); v1 reference: [anchor-v1.md](anchor-v1.md))

## Under the hood

Anchor v2 sits on **pinocchio** (`#![no_std]`, `AccountView`, unchecked CPI path) with a trait-based core (`AnchorAccount`, `AccountConstraint<A>`, `Id`, `Discriminator`). What it generates from your items:

- the Solana entrypoint, allocator, panic handler, and an instruction dispatcher keyed by discriminator
- per-accounts-struct `TryAccounts` (loads accounts in declared order, runs constraints), typed `Bumps`, account-meta builders, `Resolved` structs, IDL metadata
- `program::instruction::*` (implements `InstructionData`), `program::accounts::*` (implements `ToAccountMetas`), `program::cpi::*` (behind the `cpi` feature)

Mental model for a handler call: the runtime hands the program a flat list of `AccountView`s; Anchor walks them in field order, wraps each in the declared type (checking owner/discriminator/length/signer/etc.), applies constraints, then calls your handler with the typed struct. Field order is validation order: a constraint that references a sibling needs that sibling declared **earlier**.

## Program structure

```rust
use anchor_lang::prelude::*;
declare_id!("<program id>");              // `anchor keys sync` keeps it equal to target/deploy/<name>-keypair.json

#[program]
pub mod my_program {
    use super::*;
    pub fn do_thing(ctx: &mut Context<DoThing>, arg: u64) -> Result<()> { /* ... */ Ok(()) }
}
```

- Every public fn in `#[program]` is an instruction. First param `&mut Context<T>`; further params are instruction args (wincode, borsh-wire-compatible encoding).
- `Context<T>`: `ctx.program_id`, `ctx.accounts` (validated `T`), `ctx.bumps.<field>` (typed `u8`, or `Option<u8>` for optional accounts), `ctx.remaining_accounts()` -> `&[AccountView]` (takes `&mut self`, lazy and cached, no `?`).
- Default instruction discriminator: first 8 bytes of `sha256("global:" + fn_name)`. Account discriminator: `sha256("account:" + StructName)[..8]`. `#[discrim = N]` switches an instruction to a 1-byte discriminator; it is **all-or-nothing** per program (every handler needs a unique byte).
- `#[access_control(Accs::check(&ctx))]` runs a guard before the handler; useful for checks that need instruction args (constraints run before args are unpacked).
- `#[constant]` exports a const into the IDL (seed tags, limits) so clients stay in sync.
- Multi-file layout (default template): `lib.rs` declares modules and forwards to `instructions::<name>::handler(ctx)`.

## Account types

| Type | Use |
|---|---|
| `Account<T>` | Program-owned fixed-size zero-copy state (`T: Pod`). Layout `[8 disc][repr(C) T]`. Load validates owner, discriminator, min length; exit is a no-op |
| `BorshAccount<T>` | Variable-length state (`#[account(borsh)]`): deserialize on load, serialize on exit, holds a borrow guard |
| `Slab<H, Item>` | Pod header + length-prefixed Pod item tail (`try_push`, `pop`, `iter`, index, resize). `Account<T>` is `Slab<T, HeaderOnly>` |
| `Option<A>` | Optional slot. Absent = the **program id** passed as the address; bumps become `Option<u8>` |
| `Nested<T>` | Inline another `#[derive(Accounts)]` struct; flattened, consumes no extra slot |
| `Box<A>` | Heap-box large wrappers |
| `Signer` | Must have signed |
| `Program<T: Id>` | Pins a program id (`System`, `Token`, `Token2022`, `AssociatedToken`, your own `Id` impl); checks executable under `guardrails` |
| `SystemAccount` | Owned by the System Program (wallets, SOL-only PDAs) |
| `UncheckedAccount` | **No validation.** Pair with `address`/`owner`/`seeds`/`constraint` or manual checks |
| `Sysvar<T>` | `Clock`, `Rent`, `Instructions` only (`SlotHashes` unsupported; use the syscall via pinocchio) |
| `InterfaceAccount<T>` | (`anchor_spl::token_interface`) Accept Token **or** Token-2022 owned mint/token accounts |

`#[account]` (zero-copy default) enforces: all fields Pod, `#[repr(C)]`, no padding (size = sum of fields), adds discriminator and `Owner` impl. SPL accounts (`Mint`, `TokenAccount`) have no Anchor discriminator and are `SlabSchema` over the token program's layout at offset 0; read through accessors (`amount()`, `mint()`, `owner()` = token authority, `decimals()`, `supply()`).

Pod helpers: `PodU16/32/64/128`, `PodI16/32/64/128` (little-endian `[u8; N]`, alignment 1; `.get()`, `From<native>`, `checked_{add,sub,mul,div}` -> `Option<Self>`, `saturating_*`, `.is_zero()`); `PodU8/PodI8` are aliases of `u8/i8`; `PodBool` (any non-zero = true); `PodVec<T, MAX>`; `#[pod_wrapper] #[repr(u8)] enum` -> `Pod<Name>` with validated `==`/`.into()` (raw `.0` bypasses validation).

Borsh sizing: `#[derive(InitSpace)]` + `#[max_len(N)]` (`#[max_len(N, M)]` nested); `space = 8 + T::INIT_SPACE` (8 = discriminator). For `Account<T>`, `init` derives size automatically from `Space`.

## Constraints

| Constraint | Effect |
|---|---|
| `mut` | Writable required; loaded mutably |
| `signer` | `is_signer` (prefer `Signer` type) |
| `init`, `payer = x`, `space = n` | Create via System Program; `payer` required; `space` needed for Borsh |
| `init_if_needed` | Create if absent, else validate; adds re-init surface, use sparingly |
| `zeroed` | Initialize an allocated account whose discriminator is all zero |
| `seeds = [...]`, `bump` / `bump = expr` | Verify PDA; plain `bump` finds canonical bump, `bump = x` verifies a stored one |
| `seeds::program = expr` | Derive against another program id |
| `address = expr` | `account.address() == expr` (`Into<Address>`); the preferred relation check |
| `owner = expr` | Owner equals expr |
| `executable` | Executable flag set |
| `constraint = expr` / `constraint(expr @ Err)` | Custom boolean; repeatable; fires in source order; bare failure is `ConstraintRaw` |
| `has_one = field` | **Deprecated**; use `address = parent.field` on the sibling |
| `close = dest` | On successful exit, lamports to `dest`, data zeroed |
| `realloc = expr`, `realloc_payer`, `realloc_zero` | Resize data |
| `token::mint/authority/token_program`, `mint::decimals/authority/freeze_authority/token_program`, `associated_token::mint/authority` | Namespaced (anchor-spl): set on `init`, validate otherwise |

Namespaced constraints run through `AccountConstraint<A>` hooks: `init` (after creation), `check`, `update` (inside `update(...)`), `exit` (successful exit). Implement your own `ns::key` in a downstream crate without forking the macro.

**Duplicate accounts.** There is no `dup`/`unsafe(dup)` constraint (it is a compile error; some web docs still mention it) and no derive-level duplicate check. Protection comes from borrow tracking: data wrappers (`Account<T>`, `BorshAccount<T>`, `InterfaceAccount<T>`) take a runtime borrow when they load, so a second wrapper over the same account fails with `AccountBorrowFailed` (mut+mut, and mut+read-only; read-only+read-only may share). Wrappers without typed data (`Signer`, `SystemAccount`, `UncheckedAccount`, `Program<T>`) hold no borrow and alias freely, so enforce `a.address() != b.address()` yourself where two of them must differ. Details: [porting-anchor-v1-to-v2.md](porting-anchor-v1-to-v2.md#duplicate-accounts-fail-through-borrows).

## PDAs

```rust
#[account(init, payer = user, seeds = [b"profile", user.address().as_ref()], bump)]
pub profile: Account<Profile>,                         // create, canonical bump found
#[account(seeds = [b"profile", user.address().as_ref()], bump = profile.bump)]
pub profile: Account<Profile>,                         // verify with stored bump (cheaper)
```

- Seeds may be literals, `x.address().as_ref()`, account data, or instruction args. For args use `#[instruction(arg: Type)]` above the accounts struct.
- All-literal seeds: bump computed at macro time and baked in as a const (no runtime search). Seeds that reference accounts/args use the runtime path (with an optimization that skips repeated on-curve checks for non-empty program-owned PDAs).
- When seeds reference sibling accounts, the macro topologically sorts derivations (e.g. `vault` seeds from `config.address()`, where `config` is itself a PDA).
- Store the bump in the account and use `bump = account.bump` on later instructions.
- Clients: `find_<field>_address(...)` helpers on generated `accounts::<Struct>`, and `<Struct>Resolved` builders that derive PDAs and insert well-known programs (System, Token). Array-form seeds enable this; expression-form seeds (`seeds = X::seeds(..)`) do not.

## CPI

Typed CPI (rc.4 writes `CpiContext::<_, N>::new(..)` with `N` = accounts in the CPI; the post-rc.4 branch head drops `N`): `CpiContext::new(program_address, accounts_struct)` plus `.with_signer(&[&[seed..., &[bump]]])` for PDA signers; accounts structs hold `CpiHandle` values from `account.cpi_handle()` (read-only) / `account.cpi_handle_mut()` (writable; field must be `mut`). `CpiHandle` deliberately does not `Deref` to `AccountView`, which prevents accidental re-borrows through checked pinocchio builders. `CpiContext::invoke` uses pinocchio's `invoke_signed_unchecked`; safety comes from Rust borrow rules on the wrappers plus pinocchio borrow state.

```rust
use anchor_lang::system_program;
let cpi = CpiContext::new(
    ctx.accounts.system_program.address(),
    system_program::Transfer { from: ctx.accounts.payer.cpi_handle_mut(), to: ctx.accounts.vault.cpi_handle_mut() },
);
system_program::transfer(cpi, lamports)?;
```

- System wrappers: `transfer`, `create_account`, `allocate`, `assign`, `*_with_seed`, nonce family.
- Calling another Anchor program: depend on it with the `cpi` feature and use `callee::cpi::accounts::X { .. }` + `callee::cpi::x(ctx, args)`.
- Multiple signer PDAs: outer slice holds several seed lists; each inner slice includes its bump.
- Pin the callee: take `Program<T>` (checks the id), never an unchecked program account.

## After a CPI

v2 prevents the common v1 "forgot `reload()`" bug through borrow semantics. What you must do depends on the wrapper:

| Wrapper | After `cpi_handle_mut()` | Recovery |
|---|---|---|
| `BorshAccount<T>` | Borrow is released on every mutable handle (pending edits serialized first). Any field access panics `account borrow released`; if never reacquired, `exit()` skips write-back | `acct.reacquire_borrow_mut()?` (reruns owner/discriminator/size checks, re-deserializes) |
| `Account<T>`, `Slab<H,T>` | Reads stay live and see the callee's writes (zero-copy). Load-time checks are **not** re-run | `acct.revalidate_after_cpi()?` only if the callee could close, reassign, reinitialize as another type, or resize the account (including reentrant calls into your own program) |

Token transfers and CPIs where the callee cannot write your program-owned account need no extra step. The release/reacquire pair exists only on Borsh-backed accounts in the source; a Borsh account that **signs** a CPI (e.g. an escrow state PDA that owns a token account) must release before and reacquire after, on the same branch, before the handler ends *(from the porting guide; test it)*. `BorshAccount` also has `release_borrow()` to commit and release *before* a CPI that mutates the same account by another route. Read-only handles (`cpi_handle()`) never release the borrow.

## Tokens

(`anchor-spl`; legacy Token Program path is the most complete.)

```rust
// Mint with PDA authority; separate authority PDA keeps CPI signing simple
#[account(init, payer = payer, seeds = [b"mint"], bump, mint::decimals = 6, mint::authority = mint_authority)]
pub mint: Account<Mint>,
#[account(seeds = [b"mint-authority"], bump)]
pub mint_authority: UncheckedAccount,

// Token account: keypair / ATA / program PDA
#[account(init, payer = payer, token::mint = mint, token::authority = authority)]                          pub ta: Account<TokenAccount>,
#[account(init, payer = payer, associated_token::mint = mint, associated_token::authority = authority)]    pub ata: Account<TokenAccount>,
#[account(init, payer = payer, seeds = [b"vault", mint.address().as_ref()], bump,
          token::mint = mint, token::authority = vault_authority)]                                          pub vault: Account<TokenAccount>,
```

- Required companion accounts on init: `token_program: Program<Token>`, `system_program: Program<System>`, and `associated_token_program: Program<AssociatedToken>` for ATAs. Initialization runs in the validation path before the handler (handler can be empty).
- CPI helpers (`anchor_spl::token`): the ergonomic form is the **`TokenCpiExt`** trait on `Program<Token>`: `ctx.accounts.token_program.transfer_checked(&mut from, &mint, &mut to, &authority, signer_seeds, amount, decimals)?`, where `signer_seeds` is `&[]` when a transaction signer is the authority and `&[&seeds[..]]` for a PDA authority. Method table in [anchor-v2-api.md](anchor-v2-api.md#token-cpi). `transfer_checked` (**preferred**: passes mint and decimals), `mint_to_checked`, `burn_checked` etc. The free-function forms (`token::transfer_checked(CpiContext<TransferChecked>, ..)`) also exist.
- Validate: `token::mint = mint` (right token), `token::authority = signer_or_pda` (right owner), `address = get_associated_token_address(wallet, mint)` to lock to the canonical ATA, `mut` on balance-changing accounts.
- PDA-signed transfer: `let bump = [ctx.bumps.vault_authority]; let seeds = [b"vault-authority".as_ref(), ctx.accounts.mint.address().as_ref(), &bump]; let signer_seeds = &[&seeds[..]];` then pass `signer_seeds` to the `TokenCpiExt` call (authority account = the `vault_authority` `UncheckedAccount`).
- Amounts are base units (6 decimals: `1_000_000` = 1 token).
- **Token-2022:** `InterfaceAccount<Mint>` / `InterfaceAccount<TokenAccount>` accept both programs (and larger Token-2022 accounts with TLV extension tails). Pass the token program as an account; validate with `token::token_program = tp` / `mint::token_program = tp` and constrain an unchecked token-program field to the two known ids before using it for CPI. High-level init covers the **legacy** program only; Token-2022 account creation/extension setup uses lower-level APIs. `anchor_spl::extensions` reads fixed-size extensions via `get_extension::<T>()` (`TransferFeeConfig`, `MintCloseAuthority`, `DefaultAccountState`, `PermanentDelegate`, `TransferHook`, `MetadataPointer`, `GroupPointer`, `GroupMemberPointer`, `TransferFeeAmount`, `TransferHookAccount`). Variable-length extensions and many init flows are unsettled: keep close to the source APIs and test every extension path.

## Errors

```rust
#[error_code]                     // or #[error_code(offset = 7000)]
pub enum VaultError { #[msg("Amount must be > 0")] ZeroAmount }
```

- On chain: `ProgramError::Custom(code)`; default code base 6000. Names/messages are IDL-only (no runtime `AnchorError`, so no file/line/name at runtime).
- Macros: `require!`, `require_eq!`, `require_neq!`, `require_keys_eq!`, `require_keys_neq!`, `require_gt!`, `require_gte!` (key variants compare `Address`es).
- Never renumber/reorder variants after deployment: clients decode by code.

## Events

- `#[event]` + `emit!(Evt { .. })`: wincode encoding (borsh-wire-compatible), supports `Vec`, `String`, `Option`, enums; logged in transaction logs.
- `#[event(bytemuck)] #[repr(C)]`: fixed-size Pod only; cheapest (discriminator + memcpy).
- Logs can be truncated by RPC providers. For indexers that need replay guarantees, use **self-CPI events**: `#[event_cpi]` on the accounts struct (adds `event_authority` PDA `["__event_authority"]` and a `program` field) and `emit_cpi!(...)` (instruction data on a no-op self-CPI; the dispatcher short-circuits it after verifying the signer PDA).

## IDL and clients

- `anchor build` writes `target/idl/<name>.json` and `target/types/<name>.ts`. IDL includes instructions (discriminators, accounts with writable/signer/address/PDA metadata, args), accounts, types, events, constants, errors. `idl-build` feature drives emission and must not ship in the SBF binary.
- **Rust is the primary client/test surface**: `program::instruction::X { .. }.data()` (discriminator + args), `program::accounts::X { .. }.to_account_metas(None)`, `XResolved { only_required }` (+ `.to_instruction(resolved)`), `find_<field>_address()`.
- TypeScript: `@anchor-lang/core` (scaffold pins `^1.0.0`), `program.methods.<ix>(args).accounts({..}).rpc()/.transaction()/.instruction()`, `program.account.<name>.fetch/fetchMultiple/all`. Alpha: cross-check important transactions against the Rust helpers. `memcmp` offsets differ by wrapper: Anchor accounts start after the 8-byte discriminator; SPL accounts at 0.
- Cross-language clients: `anchor codama generate -l js,rust,go,js-umi -p clients target/idl/<name>.json` (needs Node/npx).

## CLI and config

| Command | Purpose |
|---|---|
| `anchor init [--no-install] [--template multiple\|single] [--test-template litesvm\|mollusk]` | New workspace |
| `anchor new <name>` | Add program |
| `anchor build [--program-name n] [--no-idl] [--verifiable] [--arch v3] [-- <cargo build-sbf args>]` | Build + IDL. `--arch v3` needs platform-tools >= 1.53 and Agave/Solana >= 4.0 + recent LiteSVM/Surfpool |
| `anchor test [--skip-build] [--skip-local-validator] [--validator surfpool\|legacy] [--profile]` | Run tests |
| `anchor debugger [name] [--skip-run] [--gdb]` | SBF instruction stepper TUI |
| `anchor coverage` | LCOV from SBF traces (`target/coverage/sbf.lcov`) |
| `anchor idl build/init/fetch/upgrade/close/...` | IDL management |
| `anchor keys list/sync`, `anchor program deploy/close`, `anchor verify <id>`, `anchor account <prog>.<Type> <pubkey>`, `anchor clean`, `anchor run <script>` | Utilities |
| `anchor fuzz init/run` | Reported as shipped in the rc.1 line (Crucible coverage-guided fuzzing); confirm with `anchor fuzz --help` on your install |

`Anchor.toml` essentials: `[provider] cluster, wallet`; `[programs.<cluster>] name = "ID"`; `[scripts] test = "cargo test"`; `skip_local_validator = true` for in-process (LiteSVM) tests; `[workspace] members/exclude/types`; `[toolchain] anchor_version/solana_version/package_manager`; `[hooks] pre-build/post-build/pre-test/...`; `[test]`/`[test.validator]`/`[[test.genesis]]` for validator-backed runs; `[surfpool]` for the Surfpool backend; per-suite `Test.toml`.

## Feature flags

`anchor-lang` features: `alloc` (default; needed for `Vec`/`String`), `guardrails` (default; dispatch program-id check, `is_writable` on `load_mut`, executable check on `Program<T>`), `const-rent` (off; folds the rent formula to a constant, ~90 CU saved per `create_account`, but goes stale if the rent formula changes until you rebuild and redeploy), `compat` (off; v1-shaped `debug!`, `error!`, `err!`, `pubkey!`, `Pubkey` alias, `AccountViewCompat`; `debug!` allocates and is costly), `testing` (off; mock scaffolding; implies `const-rent` and `compat`). Disable `guardrails` only after tests, fuzzing, and review show it is not catching active mistakes (saves ~300 bytes and ~1-2 CU per account).

## Performance hatches

Write idiomatic code first; measure with `anchor test --profile`; only then:

1. Literal seeds, stored bumps, `Account<T>` over Borsh, `#[event(bytemuck)]`.
2. `#[discrim = N]` one-byte discriminators (all handlers).
3. `const-rent`, `default-features = false` (production-only, post-review).
4. **Raw account access (hybrid):** keep Anchor's entry validation, drop to bytes for the hot write via `ctx.accounts.x.view()` + `borrow_unchecked_mut()` (unsafe; you own offsets and borrow uniqueness). Going fully raw means re-adding every check by hand: account count, discriminator, owner, writable, signer, borrow tracking, PDA derivation.
5. **Custom entrypoint:** `no-entrypoint` feature + your own `entrypoint` that fast-paths a discriminator and falls back to `__anchor_dispatch(input, ix_data_ptr)`. The fast path skips all generated validation for that instruction.

Each hatch trades safety for CU. Require a benchmark showing the cost, and tests for every re-implemented check.

## v1-to-v2 pitfalls

| v1 (do not write in v2) | v2 |
|---|---|
| `Context<T>` handler param | `&mut Context<T>` |
| `Account<'info, T>`, `Signer<'info>`, `Program<'info, System>` | `Account<T>`, `Signer`, `Program<System>` (no lifetimes) |
| `Pubkey`, `.key()` | `Address`, `.address()` |
| `Account<'info, T>` with `Vec`/`String` | `BorshAccount<T>` + `#[account(borsh)]` |
| `AccountLoader<'info, T>` (zero-copy) | `Account<T>` (zero-copy default). `AccountLoader` now means an internal cursor |
| `ctx.bumps.get("x").unwrap()` | `ctx.bumps.x` |
| `has_one = f` | `address = parent.f` on the sibling |
| `acct.reload()?` after CPI | `reacquire_borrow_mut()` (Borsh) / `revalidate_after_cpi()` (zero-copy, only if shape could change) |
| `space = 8 + T::INIT_SPACE` for every account | Only for Borsh; `Account<T>` sizes itself on `init` |
| `solana_program::*`, `std` | `pinocchio` / v2 re-exports; `#![no_std]` with `alloc` on |
| `to_account_info()` for CPI | `cpi_handle()` / `cpi_handle_mut()` |
| `CpiContext::new(program.to_account_info(), ..)` | rc.4: `CpiContext::<_, N>::new(program.address(), ..)`; branch head: `CpiContext::new(program.address(), ..)` |
| `Box<Account<'info, T>>`, `AccountLoader`, `.load()`/`.load_mut()`, `set_inner`, `reload()` | `Account<T>` (deref straight to `T`), `*acct = X { .. }`, `revalidate_after_cpi()` |
| `#[account(zero)]` / `zero_copy(unsafe)` | `#[account(zeroed)]` / plain `#[account]` |
| `#[account(dup)]` (exists in v1; v1 blocks duplicate mutable accounts by default) | No `dup` in v2 (compile error); borrow tracking replaces the check, and `Signer`/`UncheckedAccount`/`SystemAccount`/`Program` alias freely |
| `Migration<'info, From, To>` with `migrate()` | No direct equivalent; migrate with `BorshAccount` + version byte + `realloc`, or reserved bytes in zero-copy layouts |
| `features = ["init-if-needed"]` / `["event-cpi"]` on `anchor-lang` | Features dropped: `init_if_needed` and `emit_cpi!` always available |
| `CpiContext::new(program_id: Pubkey, accounts)` (1.x takes the program **ID**) | rc.4: `CpiContext::<_, N>::new(program.address(), accounts)` |
| `ctx.remaining_accounts` (a field) | `ctx.remaining_accounts()` (a method, `&mut self`, returns `&[AccountView]`) |
| Errors logged with name/number/message/file:line; tests match names | Only `Custom(code)`; match the number (`variant as u32 + 6000`) |
| `msg!("{:?}", x)` formatted logging | Native `msg!` has no format machinery; use `compat` `debug!` only while porting |
| Rich `AnchorError` (file/line) | Plain `ProgramError::Custom`; text lives in the IDL |
| `Sysvar<'info, T>` | `Sysvar<T>`, supported for `Clock`, `Rent`, `Instructions` only (`SlotHashes` does not compile; use the partial-read syscall via pinocchio) |
| `/// CHECK:` comments for `UncheckedAccount` | Still good practice; also the `skip-lint` setting (`[features]`) controls the safety-comment lint |

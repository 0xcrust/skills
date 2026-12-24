---
name: solana-smart-contracts
description: Solana program development in Rust with Anchor v2 (anchor-lang on pinocchio, zero-copy accounts, LiteSVM tests), including account-first program design and porting Solidity/EVM contracts to Solana. Entry point with mental model, design guidance, project setup, and program anatomy, routing to references/ for design patterns, Anchor v2 details, EVM porting, testing, and security. Use whenever the user wants to write, port, review, test, optimize, or debug a Solana program, Anchor program, or "smart contract on Solana", or mentions PDAs, CPI, SPL Token, Token-2022, IDLs, accounts constraints, Pod types, zero-copy accounts, LiteSVM, or migrating an ERC20/ERC721/ERC1155/ERC4626/Solidity contract to Solana, porting an Anchor 1.x program to Anchor 2, writing Anchor 1.x (v1) programs, even if they never say "Anchor v2".
user-invocable: true
argument-hint: "[program task]"
---

# Solana Smart Contracts (Anchor v2)

Guide for building Solana programs with Anchor v2 and for porting EVM contracts to Solana. Solana is **account-centric, not contract-centric**: a program is stateless code, and all state lives in accounts that the *caller* passes in. Most Solana bugs and most bad designs come from treating a program like a Solidity contract. Read "Mental model" and "Design guidance" before writing code.

Read the file that matches the task:

| Task | File |
|------|------|
| Choosing accounts, PDA seeds, authorities, sizes, lifecycle, contention, CU/tx-size budgets; reusable patterns (config, per-user state, vaults, escrow, bounded collections) | [references/design-patterns.md](references/design-patterns.md) |
| **Exact Anchor v2 call shapes** (write code from this): imports, Context, wrappers and their methods, Pod types, constraint syntax, lamport moves, system/token/cross-program CPI signatures, errors and codes, events, generated client API, scaffold Cargo/test files, compile-error table | [references/anchor-v2-api.md](references/anchor-v2-api.md) |
| Anchor v2 concepts and behavior: what the macros generate, after-CPI rules, tokens/Token-2022 notes, IDL/clients, CLI, feature flags, perf hatches, v1-to-v2 differences | [references/anchor-v2.md](references/anchor-v2.md) |
| **Anchor v1 (1.x, the stable line)**: setup, program anatomy, account types, constraints (incl. `dup`), PDAs, CPI (`CpiContext::new(Pubkey, ..)`), zero-copy `AccountLoader`, errors, events, `anchor-spl` token_interface, clients, testing (LiteSVM/Mollusk/fuzz), v1-specific security footguns, CLI/Anchor.toml, compile-error table | [references/anchor-v1.md](references/anchor-v1.md) |
| **Porting an Anchor v1 program to v2** (or writing v2 correctly): manifest changes, renamed accessors, zero-copy vs Borsh, borrow rules across CPIs, duplicate-account semantics, constraint changes, interfaces, hand-built `invoke`, tests, rc.4 limits | [references/porting-anchor-v1-to-v2.md](references/porting-anchor-v1-to-v2.md) |
| Worked v2 programs: the official tutorials basic-0 to basic-5 translated from v1 to v2 (plus tests), and a translation recipe | [references/tutorial-translations.md](references/tutorial-translations.md) |
| Porting Solidity/EVM: concept map, pattern conversions, ERC20/721/1155/4626/proxy/permit/AA mappings, a worked vault port | [references/porting-evm.md](references/porting-evm.md) |
| LiteSVM tests, negative-test checklist, profiling, debugger, coverage, fuzzing | [references/testing.md](references/testing.md) |
| Security review, Solana vulnerability classes, Anchor v2 defaults, checklists | [references/security.md](references/security.md) |

## Versions and maturity (read first)

- **Anchor v2 is a release candidate.** `2.0.0-rc.4` (tag commit `2cdb58ba8fd9139942ffe235ed5c5c01072138b8`, 2026-11-14) is on crates.io for `anchor-lang`, `anchor-spl` and `anchor-cli` (verified against the crates.io index); `anchor-v2-testing` (the LiteSVM harness) is **not** on crates.io and must be a git dependency pinned to that rev. The docs at `v2.anchor-lang.com` carried an "alpha" banner and their release notes stopped at `rc.2`, so the docs lag the code. The `anchor-next` branch moved past rc.4 (checked at `fab1e73`, 2026-12-01) and **its API differs**: rc.4 requires `CpiContext::<_, N>::new(..)` (const capacity `N`), the branch head does not. **Ask which revision the project pins (or read `Cargo.lock`) and write for that one; default to rc.4.** Rust: the repo's `rust-toolchain.toml` pins `1.98.0` and `anchor-spl` declares `rust-version = 1.95.0`; use a recent stable toolchain. Anchor v1.x (`1.2.x`; `master` was `1.2.2` on 2026-12-03) is the stable line: if the project has not chosen v2, write v1, using [references/anchor-v1.md](references/anchor-v1.md). Never mix v1 and v2 syntax in one answer; state which one you are writing. Porting an existing v1 program: [references/porting-anchor-v1-to-v2.md](references/porting-anchor-v1-to-v2.md).
- **Audit status: verify, do not assert.** The user of this skill states Anchor v2 is audited. The v2 docs' "Secure by default" page said "This version is not audited" when this skill was written. Reconcile before telling anyone a program is covered by an audit: ask for the audit report, and check the audited commit/release matches the one pinned in `Cargo.toml`. Audit report: `AUDIT_REPORT_URL` (fill in). Even an audited framework does not audit the *program* built on it.
- **All code in this skill is v2 syntax** (`&mut Context<T>`, no `<'info>`, `Address`, `Account<T>` zero-copy). Official Solana migration guides and most blog posts show **v1** syntax; never paste it into a v2 project. See the pitfalls table in [references/anchor-v2.md](references/anchor-v2.md#v1-to-v2-pitfalls).
- Numeric network limits below were current in late 2026 and change by governance (SIMDs). Treat them as design-time estimates and confirm against [solana.com/developers/docs/core/fees/compute-budget](https://solana.com/developers/docs/core/fees/compute-budget) and the RPC (`getMinimumBalanceForRentExemption`).
- TypeScript client support for v2 is alpha (`@anchor-lang/core ^1.0.0` is what scaffolds pin). Rust tests with generated helpers are the source of truth for instruction construction.

## Mental model

1. **Programs are stateless.** A program is an executable account owned by a loader. It stores nothing. State lives in *data accounts* the program owns. One deployed program serves unlimited users and assets (a token is a mint account under the shared Token Program, not a new deployment).
2. **Every account has five fields:** `lamports`, `data`, `owner`, `executable`, `rent_epoch` (legacy). Only the **owner program** can modify `data` or debit lamports. **Anyone** can credit lamports to a writable account. Changing `owner` requires the owner and zeroed data.
3. **The caller chooses the accounts.** An instruction lists every account it reads or writes (with signer/writable flags) up front. Your program must therefore *prove* each account is the right one: right owner, right type (discriminator), right address (PDA seeds or stored key), right relationship to its siblings, right signer. "Which accounts am I willing to accept here?" is the central design and security question. There is no `msg.sender`; authority is "this account signed" or "this PDA I derived."
4. **PDAs replace mappings and contract-held keys.** A Program Derived Address is derived from `(seeds, program_id)`, is off-curve (no private key), and only the deriving program can sign for it (via CPI signer seeds). Use PDAs for per-key state (mapping), singleton config, vault authorities, and program-controlled wallets.
5. **Storage is a refundable deposit, sized up front.** Accounts need a minimum lamport balance proportional to size (`(size + 128) * lamports_per_byte`, ~5,080 lamports/byte in Oct 2026; query the RPC). Rent is returned when you close the account. Size is fixed at creation (growth via realloc, max +10 KiB per instruction; max account 10 MiB), so design layouts deliberately.
6. **Transactions are atomic bundles.** One transaction carries many instructions to many programs, runs them in order, all-or-nothing. Max 1,232 bytes (4,096 with the v1 tx format), 1.4M CU per transaction (200k default per instruction unless raised), CPI depth 5 (SIMD-0268 raises to 9 when active), blockhash valid ~150 blocks (~30 s). Fees: 5,000 lamports/signature base + optional priority fee per CU. **Fee pressure is per writable account**, so a hot shared account serializes writers and raises their costs.
7. **Parallelism comes from disjoint writes.** Transactions that write disjoint accounts run concurrently. A single global state account that every user writes is the main scalability anti-pattern.
8. **Composability is CPI.** Programs call programs; the callee gets only the privileges (signer/writable) the caller holds. The runtime blocks `A -> B -> A` reentrancy; it does not stop you passing an attacker-chosen program or account, so pin CPI targets by program ID.
9. **Upgradeable by default.** The upgrade authority can replace code at the same program ID (no proxy). Decide deliberately: multisig-controlled authority, or burn it (`solana program set-upgrade-authority <ID> --final`).
10. **No private mempool/nonce model.** Transactions expire by blockhash. Use `finalized` commitment before releasing goods or recording settlement.

## Design guidance (recommended, not mandatory)

Offer this before writing a non-trivial program, and keep it light: a short table beats a long essay. Skip it when the user just wants a snippet. Deep patterns: [references/design-patterns.md](references/design-patterns.md).

Answer these in order; the answers become the `#[derive(Accounts)]` structs.

1. **Entities and cardinality.** What things exist (config, user position, order, pool, vault), and how many? Unbounded things must be one-account-each (PDA per entity), never one `Vec` inside a shared account.
2. **Ownership and authority.** For each account: which program owns it, who may mutate it, and how that is proven (signer, stored authority address, PDA signer). Never let the program's own PDA be both the data account and an unreviewed signer for unrelated CPIs; use a **separate authority PDA** from the data/vault account.
3. **Addressing.** Treat PDAs as a key/value store: seeds are the key, the account is the value. Seeds per account: unique static tag first, then the owner's address (one record per user, no squatting), then discriminating fields; stable, array-form (so IDLs/clients can auto-derive), no ambiguity from adjacent variable-length seeds, each seed <= 32 bytes (hash longer ones). Clients must be able to derive every address from inputs they already have. Store the canonical bump in the account to avoid re-searching.
4. **Layout.** Fixed-size and hot -> `Account<T>` (zero-copy, Pod). Variable-length/enums with payloads -> `BorshAccount<T>`. Bounded dynamic lists inside one account -> `Slab<H, Item>` or `PodVec<T, MAX>`. State what the maximum size is and what the rent cost is.
5. **Lifecycle.** How is each account created (`init`, once; avoid `init_if_needed` unless truly idempotent), updated, and closed (`close = dest`), and what happens to dependents when it closes?
6. **Contention.** Which accounts does every user transaction write? Shard or move per-user state to per-user accounts, and push aggregates to be computed off-chain or lazily.
7. **CPI graph and trust.** Which programs are called, with which accounts and whose signature? Pin program IDs (`Program<T>`), validate mints/token programs, decide Token vs Token-2022 support up front.
8. **Budgets.** Estimate CU per instruction and transaction size (accounts x 32 bytes, plus signatures and data). Plan address lookup tables if a flow needs many accounts.
9. **Observability.** Which state changes need events for indexers (`emit!` for logs, `emit_cpi!` when log truncation would lose data)?
10. **Upgrade and admin.** Who holds upgrade authority and admin keys; is there a pause path; is there a migration story for account layouts (version byte or discriminator reserve)?

A minimal design artifact (use as the agent's own scratchpad or show the user):

| Account | Owner | Seeds | Layout | Mutated by | Authority proof | Created / closed |
|---|---|---|---|---|---|---|
| `Config` | this program | `["config"]` | `Account<Config>` | `set_fee` | `address = config.admin` + `Signer` | init once / never |
| `Position` | this program | `["position", user, market]` | `Account<Position>` | `deposit`, `withdraw` | `Signer == position.owner` | init / `close` at zero |
| `Vault` token acct | Token Program | `["vault", mint]` | SPL token account | CPI only | `vault_authority` PDA signs | init once |

## Project setup

Prerequisites: Rust (via rustup), Solana/Agave CLI on `PATH`. On Windows use WSL. Verify: `rustc --version && cargo --version && solana --version`.

Install the v2 CLI (rc.4 is on crates.io; the branch head is git-only):

```bash
cargo install anchor-cli --version 2.0.0-rc.4 --locked --force
# or the branch head (newer, API may differ from rc.4):
# cargo install --git https://github.com/otter-sec/anchor.git --branch anchor-next anchor-cli --locked --force
# macOS link error "could not parse bitcode object file"? Retry with CARGO_PROFILE_RELEASE_LTO=off
```

This overwrites any existing `anchor` binary (including AVM's). To keep both, run the v2 binary from a source checkout.

```bash
anchor init --no-install counter   # modular template + LiteSVM Rust tests, no Node needed
cd counter
anchor keys sync                   # make declare_id! match target/deploy/<name>-keypair.json
anchor build                       # .so in target/deploy, IDL in target/idl, TS types in target/types
anchor test                        # runs `cargo test` (LiteSVM), no validator
```

Program crate `programs/<name>/Cargo.toml` (rc.4 from crates.io; `anchor init` itself scaffolds git dependencies on the branch head):

```toml
[features]
default = []
cpi = ["no-entrypoint"]          # lets other programs CPI into this one
no-entrypoint = []
no-log-ix-name = []
idl-build = []
profile = ["anchor-v2-testing/profile"]   # powers `anchor test --profile`, `anchor debugger`, `anchor coverage`

[dependencies]
anchor-lang = "2.0.0-rc.4"
anchor-spl  = "2.0.0-rc.4"                                  # tokens / Token-2022 (only if needed)
wincode     = { version = "0.6", features = ["derive"] }    # direct dependency: #[program] expands to wincode paths; keep it on anchor-lang's line
bytemuck    = { version = "1", features = ["derive"] }      # only for hand-written Pod structs

[dev-dependencies]
anchor-v2-testing = { git = "https://github.com/otter-sec/anchor.git", rev = "2cdb58ba8fd9139942ffe235ed5c5c01072138b8" }   # not on crates.io
```

The workspace `Cargo.toml` sets `[profile.release] overflow-checks = true, lto = "fat", codegen-units = 1`; keep `overflow-checks` on. Full scaffold files: [references/anchor-v2-api.md](references/anchor-v2-api.md#cargo-and-scaffold).

Pin a specific commit/tag (`rev = "..."`) for anything beyond experiments. Keep default features (`alloc`, `guardrails`) until tests, fuzzing, and review justify removing anything. Never ship `idl-build` in a deployed SBF binary. Scaffold layout (modular template): `src/{lib.rs, instructions.rs, instructions/<ix>.rs, state.rs, error.rs, constants.rs}`; `--template single` gives one `lib.rs`.

## Program anatomy

One compact v2 example: admin-gated config PDA, per-program SOL vault PDA, a deposit via System Program CPI, a withdraw signed by the vault PDA, a typed error, an event, and checked math. *Written from the v2 docs; compile it against the pinned Anchor revision before relying on it, since the API is still moving.*

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("3ynNB373Q3VAzKp7m4x238po36hjAGFXFJB4ybN2iTyg"); // replace via `anchor keys sync`

#[program]
pub mod sol_vault {
    use super::*;

    pub fn initialize(ctx: &mut Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.admin = *ctx.accounts.admin.address();
        config.total_deposited = PodU64::from(0);
        config.bump = ctx.bumps.config;
        Ok(())
    }

    pub fn deposit(ctx: &mut Context<Deposit>, lamports: u64) -> Result<()> {
        require!(lamports > 0, VaultError::ZeroAmount);

        let cpi = CpiContext::<_, 2>::new(   // rc.4: N = accounts in the CPI (Transfer has 2). Branch head: CpiContext::new(..)
            ctx.accounts.system_program.address(),
            system_program::Transfer {
                from: ctx.accounts.depositor.cpi_handle_mut(),
                to: ctx.accounts.vault.cpi_handle_mut(),
            },
        );
        system_program::transfer(cpi, lamports)?;

        let total = ctx
            .accounts
            .config
            .total_deposited
            .checked_add(PodU64::from(lamports))
            .ok_or(VaultError::Overflow)?;
        ctx.accounts.config.total_deposited = total;

        emit!(Deposited { depositor: *ctx.accounts.depositor.address(), lamports });
        Ok(())
    }

    pub fn withdraw(ctx: &mut Context<Withdraw>, lamports: u64) -> Result<()> {
        let signer_seeds: &[&[&[u8]]] = &[&[b"vault", &[ctx.bumps.vault]]];
        let cpi = CpiContext::<_, 2>::new(   // rc.4: N = accounts in the CPI (Transfer has 2). Branch head: CpiContext::new(..)
            ctx.accounts.system_program.address(),
            system_program::Transfer {
                from: ctx.accounts.vault.cpi_handle_mut(),
                to: ctx.accounts.admin.cpi_handle_mut(),
            },
        )
        .with_signer(signer_seeds);
        system_program::transfer(cpi, lamports)
    }
}

#[derive(Accounts)]
pub struct Initialize {
    #[account(mut)]
    pub admin: Signer,
    #[account(init, payer = admin, seeds = [b"config"], bump)]
    pub config: Account<Config>,
    pub system_program: Program<System>,
}

#[derive(Accounts)]
pub struct Deposit {
    #[account(mut)]
    pub depositor: Signer,
    #[account(mut, seeds = [b"config"], bump = config.bump)]
    pub config: Account<Config>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: SystemAccount,
    pub system_program: Program<System>,
}

#[derive(Accounts)]
pub struct Withdraw {
    // Field order matters: `config` must be declared before anything that references it.
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<Config>,
    #[account(mut, address = config.admin)]
    pub admin: Signer,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: SystemAccount,
    pub system_program: Program<System>,
}

#[account]
pub struct Config {
    pub admin: Address,
    pub total_deposited: PodU64,
    pub bump: u8,
}

#[event]
pub struct Deposited {
    pub depositor: Address,
    pub lamports: u64,
}

#[error_code]
pub enum VaultError {
    #[msg("Amount must be greater than zero")]
    ZeroAmount,
    #[msg("Arithmetic overflow")]
    Overflow,
}
```

What to notice (these generalize):

- **Validation is declared, not coded.** Owner, discriminator, signer, writable, PDA seeds, and `address =` relationships run before the handler. The handler body is business logic.
- **Authority is an account relationship.** `address = config.admin` plus `Signer` is the `onlyOwner` equivalent. `has_one` still parses but is deprecated.
- **Zero-copy state.** `Account<Config>` reads/writes account bytes in place (layout `[8-byte discriminator][repr(C) Config]`); mutations need no serialize step. Fields are Pod: use `PodU64` etc. (alignment-1) and `PodBool`; the macro rejects padding at compile time.
- **PDA signing.** `with_signer(&[&[seeds..., &[bump]]])` makes the program sign as the PDA. Pass `ctx.bumps.<field>` (or a stored bump) as the last seed.
- **Writable CPI accounts use `cpi_handle_mut()`; read-only use `cpi_handle()`.** The field must be `mut` in the accounts struct.
- **No `AnchorError` at runtime.** Errors are `ProgramError::Custom(code)`; names/messages live in the IDL. Default code offset is 6000 (`#[error_code(offset = N)]` to change).

## Core workflow

1. Clarify the program's job and (if non-trivial) sketch the account table above.
2. Define state (`#[account]` structs), then one accounts struct per instruction, then handlers.
3. Write LiteSVM tests with the generated `instruction::*` / `accounts::*` helpers, including **negative tests** (wrong account, wrong signer, duplicates, reinit). See [references/testing.md](references/testing.md).
4. `anchor build` (emits IDL) then `anchor test`. Profile CU with `anchor test --profile`; debug with `anchor debugger`.
5. Review against [references/security.md](references/security.md) before deployment; keep default features until reviewed.
6. Deploy (`anchor program deploy` / `solana program deploy`), decide upgrade authority, consider a verified build (`anchor build --verifiable`, `anchor verify <program-id>`).

For automation or agents invoking the CLI non-interactively, set `NO_DNA=1` (destructive commands still need their explicit bypass flags).

## Pre-flight checklist (run this on every program you write)

You usually cannot compile in chat, so check your own code against these before sending it. Each item is a real compile or runtime failure in v2.

1. **Syntax is v2:** `&mut Context<T>`, no `<'info>`, `Address` not `Pubkey`, `.address()` not `.key()`, `cpi_handle[_mut]()` not `to_account_info()`.
2. **Every zero-copy state struct is padding-free and Pod:** no `bool`/`Option`/`String`/`Vec`/data-enums; either all alignment-1 fields (`Address`, `PodU64`, `u8`, `[u8; N]`) or ordered large-to-small with explicit `_pad`. When unsure, use `Pod*` types.
3. **Every account that is mutated, debited, or CPI'd as writable has `#[account(mut)]`.** Mutating through a read-only load panics.
4. **Field order:** anything referenced by a sibling constraint (`address = config.admin`, `seeds = [.., user.address()]`) is declared earlier. `payer` is `#[account(mut)] Signer`.
5. **`init` requirements:** `payer`, `system_program: Program<System>`; for SPL init also `token_program: Program<Token>` (and `associated_token_program` for ATAs). No `space` on `Account<T>`; `space` on `BorshAccount`; `Slab::space_for(n)` for tails.
6. **PDAs:** unique literal tag first; `bump` on init, `bump = acct.bump` afterwards; store the bump in the account; for PDA signing pass `&[tag, keys..., &[bump]]`.
7. **Authority:** every state-changing instruction ties a `Signer` to the specific state (`address = state.authority`). No `UncheckedAccount` without `address`/`seeds`/`owner` or a `/// CHECK:` reason.
8. **CPI:** callee pinned (`Program<T>` or `address = X::ID`); writable handles from `cpi_handle_mut()` on `mut` fields; signer seeds include the bump; token calls use `*_checked` with decimals. On rc.4 `CpiContext::<_, N>::new(..)` with `N` >= the CPI's account count (fields + remaining); a `BorshAccount` that signs a CPI needs `release_borrow()` before and `reacquire_borrow_mut()` after (same branch); the same account in two data-wrapper fields fails with `AccountBorrowFailed`.
9. **Manifest:** `wincode` is a direct dependency on the same line as `anchor-lang`; SPL `init` constraints name `token::token_program` when the program is an `Interface`; no `Box<Account<..>>`, no `has_one` (use `address = parent.field`), no `#[account(dup)]`.
10. **Math:** `checked_*` or `Pod*` `checked_*`, u128 intermediates for products, explicit rounding, zero-amount guards.
11. **Errors:** custom enum named distinctly from the framework's `ErrorCode`; never reorder variants; arguments used in constraints declared with `#[instruction(..)]` above `#[derive(Accounts)]`.
12. **Client side:** instruction data and accounts built with the generated `instruction::*` / `accounts::*` / `*Resolved` helpers; PDA seeds in tests come from `find_<field>_address`.
13. **Say what you could not verify** (anything not compiled, any API you inferred). For uncertain signatures consult [references/anchor-v2-api.md](references/anchor-v2-api.md) and say so when it disagrees with the compiler.

## Quick decision rules

- Fixed-size state? `Account<T>`. Has `Vec`/`String`/payload enums? `#[account(borsh)]` + `BorshAccount<T>` (size with `#[derive(InitSpace)]` + `#[max_len(N)]`, `space = 8 + T::INIT_SPACE`). Bounded list in one account? `PodVec<T, MAX>` or `Slab<H, Item>`.
- Per-user/per-entity state? One PDA each, seeds `[b"tag", owner, ...]`. Do not keep unbounded collections in shared accounts.
- Variable number of accounts? Prefer declared fields (they get IDL metadata, resolution, duplicate checks). Use `ctx.remaining_accounts()` (returns `&[AccountView]`, no `?`) only when the count is genuinely data-dependent, and validate every one by hand.
- Token accounts? Validate `token::mint` and `token::authority`; call `ctx.accounts.token_program.transfer_checked(&mut from, &mint, &mut to, &authority, signer_seeds, amount, decimals)` (`TokenCpiExt`; pass `&[]` when a transaction signer is the authority); hold program funds in a token account whose authority is a **separate** PDA. Accepting Token-2022? Use `InterfaceAccount<T>` and read the extension security notes in [references/security.md](references/security.md).
- After a CPI, touching an account the callee may have changed? `BorshAccount` needs `reacquire_borrow_mut()`; zero-copy wrappers need `revalidate_after_cpi()` only if the callee could close/reassign/resize the account (including reentrant self-calls). Table in [references/anchor-v2.md](references/anchor-v2.md#after-a-cpi).
- Need an event indexers can trust? `emit_cpi!` (with `#[event_cpi]`) survives log truncation; `emit!` is cheaper but log-only.
- Tempted by `init_if_needed`, `UncheckedAccount`, raw account access, a custom entrypoint, or `default-features = false`? Each removes a check. (There is no `dup`/`unsafe(dup)` constraint in v2: duplicate *data* accounts are rejected by borrow tracking, while `Signer`/`SystemAccount`/`UncheckedAccount`/`Program` may alias freely, so add `constraint = a.address() != b.address()` where two such accounts must differ.) Use only with a stated reason, a test that exercises it, and measurements (CU) justifying it.

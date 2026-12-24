# Anchor v1 (1.x) Reference

Anchor 1.x (`anchor-lang` / `anchor-spl` / `anchor-cli` **1.2.x**; `master` was `1.2.2` on 2026-12-03, the v1 docs show 1.2.0) is the **stable** line. Write v1 when the project is on v1, when the user has not chosen v2, or when production safety and ecosystem tooling matter more than v2's CU and binary-size gains. For v2 see [anchor-v2-api.md](anchor-v2-api.md); to move a program across see [porting-anchor-v1-to-v2.md](porting-anchor-v1-to-v2.md). Sources: the v1 docs (`v2.anchor-lang.com/docs/v1/...`, read from the repo's `docs-v2/src/content/docs/v1`) and the 1.2.2 source/templates on `otter-sec/anchor` `master`. Examples marked *(verified)* come from the repo's own templates/doc code; everything else is standard v1 usage and should be compile-checked.

Contents: [When to choose v1](#when-to-choose-v1) · [Setup](#setup) · [Program anatomy](#program-anatomy) · [Account types](#account-types) · [Constraints](#constraints) · [PDAs](#pdas) · [CPI](#cpi) · [Account space](#account-space) · [Zero-copy](#zero-copy-accountloader) · [Errors](#errors) · [Events](#events) · [Tokens](#tokens-anchor-spl) · [IDL and clients](#idl-and-clients) · [Testing](#testing) · [Security notes](#security-notes-specific-to-v1) · [CLI and Anchor.toml](#cli-and-anchortoml) · [Cargo features](#cargo-features) · [v1 compile and runtime errors](#v1-compile-and-runtime-errors)

## When to choose v1

| Situation | Pick |
|---|---|
| Existing v1 codebase, mainnet funds, wants least surprise, TypeScript-heavy stack, integrates with libraries that import `anchor-lang` v1 types | **v1** |
| New project where CU / binary size dominate, team is comfortable with Pod/zero-copy and a release candidate | v2 (see the audit/maturity caveats in [../SKILL.md](../SKILL.md#versions-and-maturity-read-first)) |
| Unsure | Ask. Do not mix: a v1 snippet will not compile in v2 and vice versa |

The 1.2 CLI can scaffold either: `anchor init --anchor-version v1` (default) or `--anchor-version v2`; same for `anchor new`.

## Setup

```bash
# Quick installer (Rust, Solana/Agave CLI, Anchor CLI, Surfpool, Node, Yarn):
curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash
# Manual: rustup; Solana CLI:  sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"
# Anchor via AVM (docs recommend), repo is otter-sec/anchor:
cargo install --git https://github.com/otter-sec/anchor avm --locked --force
avm install latest && avm use latest          # `avm use` is required after every install
# or a pinned CLI without AVM:
cargo install --git https://github.com/otter-sec/anchor --tag v1.2.0 anchor-cli --locked
```

Reference versions from the v1 docs: Rust `1.95.0`, Solana CLI `4.1.2` (Agave), `anchor-cli 1.2.0`, Surfpool `1.5.0`, Node `24`, Yarn `1.22`. Windows requires WSL. Linux build prerequisites: `build-essential pkg-config libudev-dev llvm libclang-dev protobuf-compiler libssl-dev`. AVM also manages Solana and platform-tools versions: `avm solana install [<version>]`, `avm platform-tools install [<version>]`. Node/Yarn are needed only for `mocha`/`jest` TypeScript test templates; the default **LiteSVM** template is pure Rust.

```bash
anchor init my_project [--template multiple|single] [--test-template litesvm|mollusk|mocha|jest]
anchor keys sync     # make declare_id! match target/deploy/<name>-keypair.json (run after cloning)
anchor build         # target/deploy/<name>.so, target/idl/<name>.json, target/types/<name>.ts
anchor test          # builds, deploys, runs tests; with cluster = "Localnet" starts/stops a local validator
anchor program deploy
```

Non-interactive/agent use: prefix with `NO_DNA=1` (`NO_DNA=1 anchor test --detach`, `NO_DNA=1 anchor program close <ACCOUNT> --bypass-warning`).

Scaffold manifests *(verified, 1.2.2 template)*:

```toml
# workspace Cargo.toml
[workspace]
members = ["programs/*"]
resolver = "2"
[workspace.package]
edition = "2021"
rust-version = "<MSRV>"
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
[lib]
crate-type = ["cdylib", "lib"]
name = "<name_snake>"

[features]
default = []
cpi = ["no-entrypoint"]
no-entrypoint = []
no-log-ix-name = []
idl-build = ["anchor-lang/idl-build"]      # add "anchor-spl/idl-build" when using anchor-spl
anchor-debug = []
custom-heap = []
custom-panic = []

[dependencies]
anchor-lang = "1.2.0"
# anchor-lang = { version = "1.2.0", features = ["init-if-needed", "event-cpi"] }   # opt-in features

[dev-dependencies]   # litesvm template
litesvm = "0.15.0"
solana-message = "4"
solana-transaction = "4"
solana-signer = "3"
solana-keypair = "3"
# mollusk template instead: mollusk-svm = "~0.10", solana-account = "3", solana-pubkey = "3", solana-sdk-ids = "3"
```

## Program anatomy

Scaffold program *(verified)*:

```rust
use anchor_lang::prelude::*;

declare_id!("<id>");

#[program]
pub mod my_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.counter.count = 0;
        ctx.accounts.counter.authority = ctx.accounts.payer.key();

        let cpi_accounts = anchor_lang::system_program::Transfer {
            from: ctx.accounts.payer.to_account_info(),
            to: ctx.accounts.counter.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(anchor_lang::system_program::ID, cpi_accounts);   // 1.x: program ID (Pubkey)
        anchor_lang::system_program::transfer(cpi_ctx, HELLO_WORLD_LAMPORTS)?;
        Ok(())
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        require_keys_eq!(ctx.accounts.counter.authority, ctx.accounts.authority.key(), ErrorCode::Unauthorized);
        require!(ctx.accounts.counter.count < MAX_COUNT, ErrorCode::CounterOverflow);
        ctx.accounts.counter.count += 1;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init, payer = payer, space = 8 + Counter::INIT_SPACE, seeds = [COUNTER_SEED], bump)]
    pub counter: Account<'info, Counter>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut, seeds = [COUNTER_SEED], bump)]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Counter { pub count: u64, pub authority: Pubkey }

#[constant] pub const COUNTER_SEED: &[u8] = b"counter";
#[error_code] pub enum ErrorCode { #[msg("Only the counter authority can update this counter")] Unauthorized, #[msg("Counter has reached the maximum value")] CounterOverflow }
```

- Handler: `fn(ctx: Context<T>, args...) -> Result<()>` (`Context` by value). `Result<T>` is `core::result::Result<T, anchor_lang::error::Error>`.
- `Context<'a,'b,'c,'info,T>` fields: `program_id: &Pubkey`, `accounts: &mut T`, `remaining_accounts: &[AccountInfo<'info>]` (a **field**, not a method; neither deserialized nor validated), `bumps: T::Bumps` (typed: `ctx.bumps.counter`).
- Discriminators: accounts `sha256("account:<StructName>")[..8]`; instructions `sha256("global:<name>")[..8]`. `init` writes it; deserialization checks it. Override with `#[account(discriminator = 12)]` / `[1,2,3,4]` / a const (all-zero is rejected for accounts). Account structs use **Borsh** by default.
- Every `init` must reserve **8 extra bytes** for the discriminator (`space = 8 + ...`).
- Multi-file layout (default `--template multiple`): `lib.rs` (`pub mod constants; error; instructions; state;` + handlers forwarding to `instructions::<ix>::handle_*`), `instructions/*.rs`, `state/*.rs`, `constants.rs`, `error.rs`.

## Account types

| Type | Check |
|---|---|
| `Account<'info, T>` | Deserializes into an owned `T` (Borsh) and checks owner == program id (`T: Owner + Discriminator`). Mutations persist on exit if `mut` |
| `Signer<'info>` | Account signed the transaction |
| `SystemAccount<'info>` | Owned by the System Program |
| `Program<'info, T>` | Account is the executable program `T` (`System`, `Token`, your own) |
| `Interface<'info, T>` | One of a set of programs sharing an interface (`TokenInterface` = Token or Token-2022) |
| `InterfaceAccount<'info, T>` | Token/mint account owned by either token program (`token_interface::{Mint, TokenAccount}`) |
| `Sysvar<'info, T>` | A sysvar (`Clock`, `Rent`, ...) deserialized |
| `UncheckedAccount<'info>` | No checks; **requires a `/// CHECK:` comment** |
| `AccountInfo<'info>` | Raw; prefer `UncheckedAccount` |
| `Box<Account<'info, T>>` | Heap-allocate large accounts to avoid the 4 KB stack frame |
| `Option<Account<'info, T>>` | Optional account (`None` omitted by the client) |
| `AccountLoader<'info, T>` | Zero-copy access (`#[account(zero_copy)]`): `load()`, `load_mut()`, `load_init()` |
| `Migration<'info, From, To>` | Account deserializes as `From` and is migrated to `To` on exit; pair with `realloc`. `migrate(To{..})`, `into_inner(To{..})`, `into_inner_mut(..)` |

Methods on `Account<'info, T>`: `key()`, `to_account_info()`, `reload()?` (re-read data after a CPI that changed it), `set_inner(T)`, `close(dest)`, deref to `T`.

## Constraints

Syntax `#[account(...)]`, optional `@ MyError` custom error on most constraints.

| Constraint | Meaning |
|---|---|
| `mut` | Writable and persisted on exit |
| `signer` | Signed (prefer `Signer`) |
| `dup` | Allow the same **mutable serializing account** to be passed twice. v1 **blocks duplicate mutable accounts by default**; `UncheckedAccount`, `Signer`, `SystemAccount`, `AccountLoader`, `Program`, `Interface` already allow duplicates. (`dup` does **not** exist in v2) |
| `init`, `payer = x`, `space = n` | Create via System Program and write the discriminator |
| `init_if_needed` | Create if absent; needs `features = ["init-if-needed"]` on `anchor-lang`; adds re-initialization risk |
| `seeds = [...]`, `bump` / `bump = expr`, `seeds::program = expr` | PDA check (`seeds` and `bump` always together) |
| `has_one = field` | Account's stored `field` equals the sibling account's key |
| `address = expr` | Key equals `expr` |
| `owner = expr` | Owner equals `expr`; cannot override the owner of a typed `Account<T>`, so use `UncheckedAccount` + `owner =` when you need it |
| `executable` | Is a program |
| `zero` | Discriminator is zero: for accounts larger than 10 KiB created by a separate System Program instruction (up to 10 MiB), initialized via `load_init()` |
| `close = target` | Send lamports to `target`, zero the data |
| `constraint = expr` | Custom boolean |
| `realloc = n, realloc::payer = p, realloc::zero = bool` | Resize at instruction start; additive: payer funds rent; subtractive: **all lamports above the new rent-exempt minimum go back to `realloc::payer`**, so never shrink accounts that deliberately hold extra lamports (vaults) |
| `discriminator = expr` | Custom discriminator (not all-zero) |
| `token::mint/authority/token_program` | Create/validate token accounts |
| `mint::authority/decimals/freeze_authority/token_program` | Create/validate mints (`= None` allowed for `freeze_authority`; `mint::authority = None` not with `init`) |
| `associated_token::mint/authority/token_program` | Create/validate ATAs |

## PDAs

```rust
#[account(init, payer = signer, space = 8 + 1, seeds = [b"hello_world", signer.key().as_ref()], bump)]
pub pda_account: Account<'info, CustomAccount>,
#[account(seeds = [b"hello_world"], bump = pda_account.bump_seed)]          // verify with a stored bump (saves CU)
pub pda_account: Account<'info, CustomAccount>,
#[account(seeds = [b"x"], bump, seeds::program = other_program.key())]    // PDA of another program
pub other_pda: SystemAccount<'info>,
```

- `seeds = []` is allowed. `init` + `seeds` + `bump` creates the PDA through the System Program. The bump found is `ctx.bumps.<field>`.
- Seeds are recorded in the IDL, so the TypeScript client resolves PDA accounts automatically (`features.resolution = true` in Anchor.toml, default).

## CPI

In 1.x `CpiContext::new(program_id: Pubkey, accounts)` takes the program **ID** *(verified in 1.2.2 source; some older doc snippets still pass an `AccountInfo`)*, and `new_with_signer(program_id, accounts, signer_seeds)`. Account structs hold `AccountInfo`s via `to_account_info()`. `.with_signer(&[&[seed..., &[bump]]])` signs for PDAs; `.with_remaining_accounts(vec)` forwards extras.

```rust
use anchor_lang::system_program::{transfer, Transfer};

// user -> PDA
let cpi = CpiContext::new(ctx.accounts.system_program.key(),
    Transfer { from: ctx.accounts.sender.to_account_info(), to: ctx.accounts.recipient.to_account_info() });
transfer(cpi, amount)?;

// PDA (System-owned) -> recipient, program signs
let seed = ctx.accounts.recipient.key();
let bump = ctx.bumps.pda_account;
let signer_seeds: &[&[&[u8]]] = &[&[b"pda", seed.as_ref(), &[bump]]];
let cpi = CpiContext::new(ctx.accounts.system_program.key(),
    Transfer { from: ctx.accounts.pda_account.to_account_info(), to: ctx.accounts.recipient.to_account_info() })
    .with_signer(signer_seeds);
transfer(cpi, amount)?;
```

Lower levels: `anchor_lang::solana_program::{program::{invoke, invoke_signed}, system_instruction}`; build `Instruction { program_id, accounts: Vec<AccountMeta>, data }` by hand when no helper exists (`AccountMeta::new(k, is_signer)` writable, `AccountMeta::new_readonly(k, is_signer)` read-only).

Calling another Anchor program: either depend on its crate with `features = ["cpi"]` (`callee::cpi::accounts::X`, `callee::cpi::x(ctx)`; and `callee::program::Callee` as `Program<'info, Callee>`), or **`declare_program!(name)`** reading `idls/<name>.json`, which generates `cpi`, `client`, `account`, `program`, `constants`, `events`, `types`, `error`, `parsers` modules with no source dependency. After a CPI that changes an account you hold, call `account.reload()?` before reading it.

## Account space

Borsh sizes (add 8 for the discriminator): `bool` 1, `u8/i8` 1, `u16` 2, `u32/f32` 4, `u64/i64/f64` 8, `u128/i128` 16, `Pubkey` 32, `[T; N]` `size(T)*N`, `Vec<T>` `4 + size(T)*len`, `String` `4 + len`, `Option<T>` `1 + size(T)`, `enum` `1 + largest variant`. `#[derive(InitSpace)]` + `#[max_len(N)]` computes it: `space = 8 + T::INIT_SPACE`. Floats fail to serialize on `NaN`.

## Zero-copy (`AccountLoader`)

For large or hot accounts (~1 KB and up, order books, event queues): `bytemuck = { version = "1.20.0", features = ["min_const_generics"] }`, then

```rust
#[account(zero_copy)]
pub struct Data { pub data: [u8; 10232] }          // derives Copy, Clone, Zeroable, Pod; repr(C)

#[account(init, space = 8 + 10232, payer = payer)] pub data_account: AccountLoader<'info, Data>,   // init max 10_240 bytes
#[account(zero)] pub big: AccountLoader<'info, Data>,                                              // > 10 KiB: create via System Program first (max 10 MiB)

let mut acct = ctx.accounts.data_account.load_init()?;   // first write; sets the discriminator
let mut acct = ctx.accounts.data_account.load_mut()?;    // later writes (account must be `mut`)
let acct = ctx.accounts.data_account.load()?;            // reads
```

Docs' figures: ~81% (1 KB) to ~90% (10 KB) fewer CU than `Account<T>`; 100 KB and 1 MB accounts only feasible zero-copy. Use `Account<T>` for small, dynamic (`Vec`, `String`), frequently changing schemas.

## Errors

```rust
#[error_code]
pub enum MyError { #[msg("My custom error message")] MyCustomError }
return err!(MyError::MyCustomError);                      // or Err(MyError::MyCustomError.into()); error!(..) builds one
require!(cond, MyError::X);  require_eq!(a, b, E);  require_neq!;  require_keys_eq!(a, b, E);  require_keys_neq!;  require_gt!;  require_gte!;
```

`anchor_lang::error::Error` is `AnchorError { error_name, error_code_number, error_msg, error_origin, compared_values }` or `ProgramError(ProgramErrorWithOrigin)`. Code ranges: >=100 instruction, >=1000 IDL, >=2000 constraint, >=3000 account, >=4100 misc, 5000 deprecated, **>=6000 custom** (`#[error_code(offset = N)]` to move). Anchor logs the error name, number, message, and file/line, so tests can match on names (unlike v2).

## Events

`#[event] pub struct E { .. }` and `emit!(E { .. })` write base64 `Program data:` log lines via `sol_log_data`; the TS client listens with `program.addEventListener('eventName', cb)`. RPC providers may **truncate logs** (events silently lost). `emit_cpi!` sends the event as instruction data of a self-CPI (more compute): enable `anchor-lang = { version = "1.2.0", features = ["event-cpi"] }`, put `#[event_cpi]` above `#[derive(Accounts)]` on the struct, call `emit_cpi!(E { .. })`. For production-grade delivery the docs recommend Geyser gRPC providers.

## Tokens (anchor-spl)

`anchor-spl = "1.2.0"` and add `"anchor-spl/idl-build"` to the program's `idl-build` feature list. Modules: `token` (legacy program), `token_2022`, `token_2022_extensions`, `token_interface` (types/instructions that work with both programs), `associated_token`. Prefer `token_interface` types so the program accepts Token and Token-2022.

```rust
use anchor_spl::token_interface::{self, Mint, MintTo, TokenAccount, TokenInterface, TransferChecked};

#[derive(Accounts)]
pub struct TransferTokens<'info> {
    pub authority: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = authority)] pub from: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, token::mint = mint)]                               pub to: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

let cpi_accounts = TransferChecked {
    mint: ctx.accounts.mint.to_account_info(), from: ctx.accounts.from.to_account_info(),
    to: ctx.accounts.to.to_account_info(), authority: ctx.accounts.authority.to_account_info(),
};
let cpi_ctx = CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts);   // PDA authority: .with_signer(signer_seeds)
token_interface::transfer_checked(cpi_ctx, amount, ctx.accounts.mint.decimals)?;
```

- Create a mint: `#[account(init, payer = signer, mint::decimals = 6, mint::authority = signer, mint::token_program = token_program)] pub mint: InterfaceAccount<'info, Mint>` (add `seeds`/`bump` for a PDA mint; the PDA can also be its own authority). Token account / ATA: `token::mint/authority/token_program` or `associated_token::mint/authority/token_program` with `associated_token_program: Program<'info, AssociatedToken>`.
- `transfer_checked`, `mint_to`, `burn`, etc. take amounts in base units. A PDA that is both the token account address and its authority signs with `.with_signer(&[&[b"token", &[bump]]])`.
- Token-2022 extensions: initialize extension state at mint/account creation; some extensions are mutually incompatible; extension CPI helpers live in `token_2022_extensions`.

## IDL and clients

- `anchor build` writes `target/idl/<name>.json` and `target/types/<name>.ts`. IDL holds instructions (8-byte discriminators, accounts, args, PDA seeds), accounts, types, events, errors, constants. `anchor idl init/fetch/upgrade/close/erase-authority/...` manage the on-chain IDL; `anchor idl build` regenerates it.
- **TypeScript:** `@anchor-lang/core` (works only with legacy `@solana/web3.js` v1 and `@solana/spl-token`, **not** web3.js v2). `new Program(idl as MyProgram, { connection })` or with an `AnchorProvider` (wallet). `program.methods.<ix>(args).accounts({..}).signers([kp]).rpc()` (also `.transaction()`, `.instruction()`; `.signers` only with `.rpc()`); accounts resolvable from the IDL (System Program, PDAs from seeds, ...) can be omitted; `program.account.<name>.fetch/all`. Types: `u64/u128/i64/i128` are `anchor.BN`; `u8/u16/u32/i8-i32/f32/f64` are `number`; `Vec<T>`/`[T;N]` are arrays; `Option<T>` is `T | null | undefined`; `String` is `string`; `Pubkey` is `PublicKey`.
- **Rust:** `anchor-client` plus `declare_program!` (IDL in an `idls/` folder). `anchor codama generate -l rust,js -p clients target/idl/<name>.json` for Codama clients.

## Testing

- **LiteSVM (default):** `litesvm = "0.15.0"` (+ `solana-message`, `solana-transaction`, `solana-signer`, `solana-keypair`). `let mut svm = LiteSVM::new(); svm.add_program_from_file(program_id, "target/deploy/<name>.so")`, `svm.airdrop(&pk, lamports)`, build a `Transaction::new(&[&kp], Message::new(&[ix], Some(&payer)), svm.latest_blockhash())`, `svm.send_transaction(tx)`, `svm.get_account(&pk)`. Also available for TS (`litesvm`) and Python (`solders.litesvm`). In v1 you can use `LiteSVM::new()` directly (no `anchor_v2_testing::svm()` needed).
- **Mollusk:** `mollusk_svm::Mollusk` with `process_and_validate_instruction(&ix, &accounts, &checks)` and chain variants; you supply every account explicitly; fast per-instruction/CU tests. `--test-template mollusk` (adds a `test-sbf` feature).
- **mocha/jest (TypeScript)** against a local validator (`anchor test`, `[scripts] test`), or **Surfpool** (`[surfpool]` in Anchor.toml) for forked-mainnet integration.
- **Fuzzing:** `anchor fuzz init <program>` (creates `fuzz/<program>/`), `anchor fuzz run <program> <test> --release [--cores N] [--stateful] [--timeout S] [--replay <crash>]`, `anchor fuzz show <program> [<crash>]` (Crucible: stateful invariants, parallel, crash minimization, LCOV). Also `anchor coverage`, `anchor debugger` (SBF).
- Tests assert on error **names** in v1 logs (`AnchorError ... Error Code: Unauthorized`) or on `Custom(6000+n)`.

## Security notes specific to v1

- **Duplicate mutable accounts are blocked by default** in v1 (since the owned-copy write-back made them dangerous); `dup` opts out. Typed non-serializing wrappers already allow duplicates, so source/destination pairs of `Signer`/`UncheckedAccount` still need explicit inequality checks.
- **Generic account types share a discriminator.** `State<u64>` and `State<u128>` pass the same check; one can deserialize as the other with unchecked trailing bytes. Use distinct structs/discriminators or a stored type tag.
- **All-zero discriminators** are rejected for accounts (indistinguishable from freshly allocated accounts); fine for events/instructions.
- **Do not hold borrowed data in account types** (references from other accounts or locals, `Cell<Option<&'info T>>`). Anchor 1.0's simplified `Context` lifetimes can let interior mutability outlive the referent.
- `init_if_needed` is opt-in by feature for a reason (re-initialization). `UncheckedAccount`/`AccountInfo` need `/// CHECK:`.
- After a CPI that mutates an account you deserialized, call `reload()`; otherwise you act on stale data.
- Subtractive `realloc` refunds *all* excess lamports to the payer: not for vaults.
- Reference exploit catalog: the Sealevel attacks repo (each case: insecure / secure / recommended); not a substitute for review.
- **Verifiable builds** (Docker required): `anchor build --verifiable` (binary in `target/verifiable`), `anchor program deploy --verifiable`, `anchor verify -p <lib-name> <program-id>` (also checks the on-chain IDL). Images: `quay.io/ottersec/anchor:<version>` for v1.0.2+, `solanafoundation/anchor` (and `backpackapp/build` before v0.31.1) on Docker Hub for older. Clean up a stuck build with `docker rm -f anchor-program`.
- `anchor security fetch -o security.json <program-id>` fetches a program's on-chain security metadata.
- Cross-check the v2 differences in [security.md](security.md).

## CLI and Anchor.toml

Commands: `init`, `new`, `build [--verifiable] [-- --features f]`, `test [--detach]`, `localnet`, `program deploy|upgrade|close`, `keys list|sync`, `idl build|init|fetch|authority|erase-authority|upgrade|close|create-buffer|set-buffer-authority|write-buffer`, `account <program>.<Type> <pubkey>`, `expand`, `shell`, `migrate`, `verify`, `cluster list`, `codama convert|generate`, `coverage`, `debugger`, `fuzz`, `security fetch`, `completions <shell>`, `legacy-idl ...`. `avm install|use|list|update|uninstall|solana|platform-tools`.

`Anchor.toml` sections: `[provider]` (`cluster`, `wallet`; required), `[scripts]` (`test = "..."`; required for tests), `skip_local_validator`, `[features]` (`resolution = true` enables IDL account resolution), `[workspace]` (`members`, `exclude`, `types`, `idls`), `[programs.<cluster>]`, `[clients]`, `[test]` (`startup_wait`, `genesis`, `upgradeable`), `[test.validator]` (`clone`, `account`), `[surfpool]` (`rpc_port`, `ws_port`, `host`, `online`, `datasource_rpc_url`, `airdrop_addresses`, `slot_time`, `log_level`, `block_production_mode`, ...), `[toolchain]` (`package_manager`, `hooks`), `[registry]` (removed).

## Cargo features

`anchor-lang` v1 opt-in features used in the docs/templates: `init-if-needed`, `event-cpi`, `idl-build`; program crate features `anchor-debug`, `cpi`, `no-entrypoint`, `no-log-ix-name`, `custom-heap`, `custom-panic`. (v1's `interface-instructions` feature and `#[interface]` are gone in v2.)

## v1 compile and runtime errors

| Symptom | Cause | Fix |
|---|---|---|
| `Missing lifetime specifier` / `<'info>` errors | Accounts struct or wrapper lacks `'info` | Add `<'info>` to the struct and each wrapper |
| `Error: AccountNotInitialized` / `ConstraintSeeds` | Wrong PDA derivation or missing account | Compare seeds order/bytes with the client; use IDL resolution |
| `ConstraintSpace` / "account data too small" | `space` omitted the 8-byte discriminator or a field | `8 + T::INIT_SPACE` or recount with the type table |
| "A mut constraint was violated" (2000) | Missing `#[account(mut)]` or client passed read-only | Add `mut` / mark writable |
| `ConstraintHasOne` (2001) | Stored key does not match the sibling account | Pass the right account; fix state |
| `AccountDiscriminatorMismatch` (3002) / `AccountOwnedByWrongProgram` (3007) | Wrong account type or owner passed | Validate the client's accounts |
| "Duplicate mutable account" style failure | Same account passed to two mutable data fields | Pass distinct accounts, or `dup` if intended |
| Stale data after CPI | No `reload()` | `ctx.accounts.x.reload()?` |
| Stack overflow `Access violation in stack frame` | Large `Account<T>` on the 4 KB frame | `Box<Account<..>>` or `AccountLoader` |
| `idl-build` compile errors | Missing `anchor-lang/idl-build` (and `anchor-spl/idl-build`) in features | Add to the `idl-build` feature list |
| Type error on `CpiContext::new(..)` | Passed an `AccountInfo` where 1.x wants the program `Pubkey` (older doc snippets show `AccountInfo`) | `CpiContext::new(program.key(), accounts)` |

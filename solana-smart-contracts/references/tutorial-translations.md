# Anchor Tutorials basic-0 to basic-5, translated to Anchor v2

The official `examples/tutorial/basic-0 ... basic-5` programs in `otter-sec/anchor` are still **Anchor v1 code** (they depend on `anchor-lang-v1`), even on the `anchor-next` branch. They teach the right concepts but cannot be pasted into a v2 project. This file shows each one in v2, what changed, and why. The programs are translated by hand from the v1 sources using the v2 library source and the v2 test programs as reference; compile them against the user's pinned revision before relying on them. Contents: [Translation recipe](#translation-recipe) · [basic-0](#basic-0-the-empty-program) · [basic-1](#basic-1-an-account-you-create-and-update) · [basic-2](#basic-2-authority-checks) · [basic-3](#basic-3-cpi-between-programs) · [basic-4](#basic-4-pda-counter-with-bump-and-custom-errors) · [basic-5](#basic-5-per-user-pda-state-machine) · [Shared test harness](#shared-test-harness)

> The tutorial sources are Anchor v1 programs; the v1 idioms they use (`Context<T>`, `<'info>`, `has_one`, `CpiContext::new(Pubkey, ..)`) are documented in [anchor-v1.md](anchor-v1.md).

## Translation recipe

For the complete v1-to-v2 rules (manifest, borrows across CPIs, duplicate accounts, constraint changes, interfaces, hand-built `invoke`) see [porting-anchor-v1-to-v2.md](porting-anchor-v1-to-v2.md); the short recipe below covers the tutorials.

Apply in this order when converting any v1 snippet:

1. `Context<T>` -> `&mut Context<T>` on every handler; delete every `<'info>`.
2. `Pubkey` -> `Address`; `.key()` / `*x.key` -> `*x.address()` (copy) or `x.address()` (reference).
3. `Account<'info, T>` -> `Account<T>` (zero-copy). Add Pod rules to the struct (no padding, no `bool`/`Option`/`String`/`Vec`), or use `#[account(borsh)]` + `BorshAccount<T>`.
4. Delete `space = ...` for `Account<T>` init (auto-sized). Keep it for `BorshAccount`.
5. `has_one = f` -> `address = parent.f` on the sibling, with `parent` declared earlier. `require_keys_eq!(signer, state.authority, Err)` -> `address = state.authority @ Err`.
6. `ctx.bumps.get("x")` / `ctx.bumps.x` -> `ctx.bumps.x` (typed `u8`).
7. `to_account_info()` for CPI -> `cpi_handle()` (read) / `cpi_handle_mut()` (write); program: `CpiContext::<_, N>::new(program.address(), accounts)` on rc.4 (`N` = accounts in the CPI; branch head: `CpiContext::new(..)`).
8. Native counters: use `PodU64` (alignment 1) or add explicit `_pad`; use `checked_add`.
9. Tests: Rust + LiteSVM with generated `instruction::*` / `accounts::*` helpers instead of mocha/TS.

## basic-0: the empty program

**Teaches:** the minimal shape: `declare_id!`, `#[program]`, an `Accounts` struct, a handler.

```rust
use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod basic_0 {
    use super::*;
    pub fn initialize(_ctx: &mut Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
```

Changes: `&mut Context`, no lifetime, an empty accounts struct needs no `<'info>`. A zero-account instruction has an `Empty`-style CPI accounts struct (`callee::cpi::accounts::Initialize::new()` when called via CPI).

## basic-1: an account you create and update

**Teaches:** `init` with `payer`, `Signer`, `Program<System>`, mutating account data, a second instruction that mutates it.

v1 used `space = 8 + 8`. In v2 zero-copy `Account<T>` sizes itself.

```rust
use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod basic_1 {
    use super::*;

    pub fn initialize(ctx: &mut Context<Initialize>, data: u64) -> Result<()> {
        ctx.accounts.my_account.data = data;
        Ok(())
    }

    pub fn update(ctx: &mut Context<Update>, data: u64) -> Result<()> {
        ctx.accounts.my_account.data = data;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {
    // New keypair-created account (no seeds): the client generates a Keypair and it co-signs.
    #[account(init, payer = user)]
    pub my_account: Account<MyAccount>,
    #[account(mut)]
    pub user: Signer,
    pub system_program: Program<System>,
}

#[derive(Accounts)]
pub struct Update {
    #[account(mut)]
    pub my_account: Account<MyAccount>,
}

#[account]
pub struct MyAccount {
    pub data: u64,
}
```

Notes:

- `Update` has **no authority check**: anyone can update. That is the point of this tutorial and a bug in a real program; basic-2 fixes it.
- `MyAccount { data: u64 }` has no padding (8 bytes, one field), so it compiles as zero-copy.
- Mutation requires `#[account(mut)]` on `my_account`; otherwise a runtime panic tells you to add it.

Test (see the [harness](#shared-test-harness)):

```rust
#[test]
fn init_then_update() {
    let (mut svm, payer) = setup();
    let acct = Keypair::new();
    let ix = basic_1::instruction::Initialize { data: 7 }.to_instruction(basic_1::accounts::Initialize {
        my_account: acct.pubkey(), user: payer.pubkey(), system_program: System::id(),
    });
    send(&mut svm, ix, &payer, &[&acct]).unwrap();
    assert_eq!(read_data(&svm, &acct.pubkey()), 7);

    let ix = basic_1::instruction::Update { data: 9 }
        .to_instruction(basic_1::accounts::Update { my_account: acct.pubkey() });
    send(&mut svm, ix, &payer, &[]).unwrap();
    assert_eq!(read_data(&svm, &acct.pubkey()), 9);
}
// read_data: bytemuck::from_bytes::<basic_1::MyAccount>(&svm.get_account(k).unwrap().data[8..]).data
```

## basic-2: authority checks

**Teaches:** storing an authority in state and gating an instruction on it.

v1 used `has_one = authority`. In v2 prefer `address = counter.authority` on the `Signer`, with `counter` declared first. `Counter { authority: Pubkey, count: u64 }` also needs care in v2: 32 + 8 = 40 bytes with alignment 8 happens to have no padding, so native `u64` works; `PodU64` is shown because it is padding-proof if fields change.

```rust
use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod basic_2 {
    use super::*;

    pub fn create(ctx: &mut Context<Create>, authority: Address) -> Result<()> {
        ctx.accounts.counter.authority = authority;
        ctx.accounts.counter.count = PodU64::from(0);
        Ok(())
    }

    pub fn increment(ctx: &mut Context<Increment>) -> Result<()> {
        let next = ctx.accounts.counter.count.checked_add(1u64).ok_or(CounterError::Overflow)?;
        ctx.accounts.counter.count = next;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Create {
    #[account(init, payer = user)]
    pub counter: Account<Counter>,
    #[account(mut)]
    pub user: Signer,
    pub system_program: Program<System>,
}

#[derive(Accounts)]
pub struct Increment {
    #[account(mut)]
    pub counter: Account<Counter>,
    // declared AFTER counter so the relation can read it
    #[account(address = counter.authority)]
    pub authority: Signer,
}

#[account]
pub struct Counter {
    pub authority: Address,
    pub count: PodU64,
}

#[error_code]
pub enum CounterError {
    #[msg("Counter overflow")]
    Overflow,
}
```

Notes:

- The `authority` passed to `create` is just data stored in state; it does not sign `create`. Only the later `increment` requires that stored key to sign.
- The old `has_one = authority` form (still accepted, deprecated warning) would be `#[account(mut, has_one = authority)] pub counter` plus `pub authority: Signer`.
- A failed authority check returns `ConstraintAddress` (Custom 2012).

Test: create with `authority = alice`; `increment` signed by alice succeeds; signed by bob fails (`assert!(format!("{:?}", err).contains("2012"))`); count read via `bytemuck::from_bytes::<basic_2::Counter>(&data[8..]).count.get()`.

## basic-3: CPI between programs

**Teaches:** one program calling another (`puppet-master` calls `puppet.set_data`).

Two crates. `puppet` is a normal program that must expose the `cpi` feature:

```toml
# programs/puppet/Cargo.toml  [features]
default = []
no-entrypoint = []
cpi = ["no-entrypoint"]
no-log-ix-name = []
idl-build = []
```

```toml
# programs/puppet-master/Cargo.toml  [dependencies]
anchor-lang = "2.0.0-rc.4"
wincode = { version = "0.6", features = ["derive"] }
puppet = { path = "../puppet", features = ["cpi"] }
```

```rust
// puppet/src/lib.rs
use anchor_lang::prelude::*;
declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod puppet {
    use super::*;
    pub fn initialize(_ctx: &mut Context<Initialize>) -> Result<()> { Ok(()) }
    pub fn set_data(ctx: &mut Context<SetData>, data: u64) -> Result<()> {
        ctx.accounts.puppet.data = data;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {
    #[account(init, payer = user)]
    pub puppet: Account<Data>,
    #[account(mut)]
    pub user: Signer,
    pub system_program: Program<System>,
}

#[derive(Accounts)]
pub struct SetData {
    #[account(mut)]
    pub puppet: Account<Data>,
}

#[account]
pub struct Data { pub data: u64 }
```

```rust
// puppet-master/src/lib.rs
use anchor_lang::prelude::*;

declare_id!("HmbTLCmaGvZhKnn1Zfa1JVnp7vkMV4DYVxPLWBVoN65L");

#[program]
pub mod puppet_master {
    use super::*;

    pub fn pull_strings(ctx: &mut Context<PullStrings>, data: u64) -> Result<()> {
        let cpi_accounts = puppet::cpi::accounts::SetData {
            puppet: ctx.accounts.puppet.cpi_handle_mut(),
        };
        // rc.4: N = 1 account in SetData. Branch head: CpiContext::new(..)
        let cpi_ctx = CpiContext::<_, 1>::new(ctx.accounts.puppet_program.address(), cpi_accounts);
        puppet::cpi::set_data(cpi_ctx, data)
    }
}

#[derive(Accounts)]
pub struct PullStrings {
    // The callee validates owner/discriminator/type of this account, so passing it through unchecked is fine.
    #[account(mut)]
    pub puppet: UncheckedAccount,
    // Pin the callee program: otherwise a caller could point the CPI at any program.
    #[account(address = puppet::ID)]
    pub puppet_program: UncheckedAccount,
}
```

Changes from v1:

- `use puppet::program::Puppet; Program<'info, Puppet>` -> v2 pins the callee with `address = puppet::ID` (a plain constant exported by `declare_id!`), or by implementing `Id` for a marker type and using `Program<Marker>`.
- `puppet::cpi::accounts::SetData { puppet: to_account_info() }` -> `cpi_handle_mut()`.
- `CpiContext::new(program.key(), ..)` -> `CpiContext::<_, N>::new(program.address(), ..)` on rc.4 (`N` = accounts in the CPI), `CpiContext::new(program.address(), ..)` on the branch head.
- To read puppet's data from puppet-master as a typed account, mirror the layout (`#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct PuppetData { data: u64 }` implementing `Owner` (`const OWNER = puppet::ID`) and `Discriminator` (`= puppet::Data::DISCRIMINATOR`)), then `Account<PuppetData>`. This is the pattern used by the v2 `caller`/`callee` test programs.
- Authority is whatever the callee enforces: here `set_data` has no authority check, so anyone can pull the strings through puppet-master. Real programs gate the callee (a signer, or a PDA signer from the caller via `.with_signer`).

Test: load both `.so` files (`svm.add_program(puppet::id(), ...)`, `svm.add_program(puppet_master::id(), ...)`), initialize puppet with a keypair account, call `pull_strings` with `puppet_program: puppet::ID`, then read the account data back.

## basic-4: PDA counter with bump and custom errors

**Teaches:** a PDA (`seeds` + `bump`), storing the canonical bump, an authority check with a custom error.

v1 stored `Counter { authority, count, bump }` with `SIZE = 8 + 32 + 8 + 1` and verified the signer with `require_keys_eq!`. In v2 the fields must be padding-free: `{ Address(32), PodU64(8), u8(1) }` is 41 bytes, alignment 1, so it compiles; with native `u64` you must instead write `{ count: u64, authority: Address, bump: u8, _pad: [u8; 7] }`.

```rust
use anchor_lang::prelude::*;

declare_id!("CwrqeMj2U8tFr1Rhkgwc84tpAsqbt9pTt2a4taoTADPr");

#[program]
pub mod basic_4 {
    use super::*;

    pub fn initialize(ctx: &mut Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.authority = *ctx.accounts.authority.address();
        counter.count = PodU64::from(0);
        counter.bump = ctx.bumps.counter;
        Ok(())
    }

    pub fn increment(ctx: &mut Context<Increment>) -> Result<()> {
        let next = ctx.accounts.counter.count.checked_add(1u64).ok_or(CounterError::Overflow)?;
        ctx.accounts.counter.count = next;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {
    #[account(mut)]
    pub authority: Signer,
    #[account(init, payer = authority, seeds = [b"counter"], bump)]
    pub counter: Account<Counter>,
    pub system_program: Program<System>,
}

#[derive(Accounts)]
pub struct Increment {
    #[account(mut, seeds = [b"counter"], bump = counter.bump)]
    pub counter: Account<Counter>,
    #[account(address = counter.authority @ CounterError::Unauthorized)]
    pub authority: Signer,
}

#[account]
pub struct Counter {
    pub authority: Address,
    pub count: PodU64,
    pub bump: u8,
}

#[error_code]
pub enum CounterError {
    #[msg("You are not authorized to perform this action.")]
    Unauthorized,
    #[msg("Counter overflow")]
    Overflow,
}
```

Changes and lessons:

- `Counter::SIZE`, `space = ...`, and `deref_mut` struct overwrite are gone; assign fields.
- `require_keys_eq!(authority, counter.authority, ErrorCode::Unauthorized)` became a declarative `address = counter.authority @ CounterError::Unauthorized`.
- `bump = counter.bump` re-verifies the stored canonical bump without searching (cheaper).
- The seeds are literal only (`b"counter"`), so the bump is resolved at macro time for `init`; `find_counter_address()` is generated for clients.
- Singleton PDA: only one counter can exist (a second `initialize` fails because the account exists).
- Name the error enum `CounterError`, not `ErrorCode`, to avoid shadowing the framework `ErrorCode` brought in by the prelude.

Test:

```rust
#[test]
fn only_authority_can_increment() {
    let (mut svm, payer) = setup();
    let ix = basic_4::instruction::Initialize {}.to_instruction(basic_4::accounts::InitializeResolved {
        authority: payer.pubkey(),
    });
    send(&mut svm, ix, &payer, &[]).unwrap();

    let (counter, _bump) = basic_4::accounts::Initialize::find_counter_address();
    let ok = basic_4::instruction::Increment {}.to_instruction(basic_4::accounts::IncrementResolved {
        authority: payer.pubkey(),
    });
    send(&mut svm, ok, &payer, &[]).unwrap();

    // wrong signer: expect Custom(6000) (Unauthorized)
    let mallory = Keypair::new();
    svm.airdrop(&mallory.pubkey(), 1_000_000_000).unwrap();
    let bad = basic_4::instruction::Increment {}.to_instruction(basic_4::accounts::IncrementResolved {
        authority: mallory.pubkey(),
    });
    let err = send(&mut svm, bad, &mallory, &[]).unwrap_err();
    assert!(format!("{:?}", err).contains("Custom(6000)"));
    let _ = counter;
}
```

(`IncrementResolved` derives the counter PDA because the seeds are literal; only `authority` is required.)

## basic-5: per-user PDA state machine

**Teaches:** one PDA per user (`["action-state", user]`), several instructions mutating a small state machine, access control per account.

The v1 program repeats an identical accounts struct for `Walk`, `Run`, `Jump`, `Reset`. In v2, handlers can share one accounts struct (the v2 `callee` program does the same with `SetData`/`noop`), and the relation check moves to `address =`.

```rust
use anchor_lang::prelude::*;

declare_id!("DuT6R8tQGYa8ACYXyudFJtxDppSALLcmK39b7918jeSC");

#[program]
pub mod basic_5 {
    use super::*;

    pub fn create(ctx: &mut Context<Create>) -> Result<()> {
        ctx.accounts.action_state.user = *ctx.accounts.user.address();
        ctx.accounts.action_state.action = PodAction::Idle;
        Ok(())
    }
    pub fn walk(ctx: &mut Context<Act>)  -> Result<()> { ctx.accounts.action_state.action = PodAction::Walk; Ok(()) }
    pub fn run(ctx: &mut Context<Act>)   -> Result<()> { ctx.accounts.action_state.action = PodAction::Run;  Ok(()) }
    pub fn jump(ctx: &mut Context<Act>)  -> Result<()> { ctx.accounts.action_state.action = PodAction::Jump; Ok(()) }
    pub fn reset(ctx: &mut Context<Act>) -> Result<()> { ctx.accounts.action_state.action = PodAction::Idle; Ok(()) }
}

#[derive(Accounts)]
pub struct Create {
    // user first: the PDA seeds below reference it
    #[account(mut)]
    pub user: Signer,
    #[account(init, payer = user, seeds = [b"action-state", user.address().as_ref()], bump)]
    pub action_state: Account<ActionState>,
    pub system_program: Program<System>,
}

#[derive(Accounts)]
pub struct Act {
    #[account(mut)]
    pub action_state: Account<ActionState>,
    // only the user stored in the state may act
    #[account(address = action_state.user)]
    pub user: Signer,
}

#[pod_wrapper]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Action { Idle = 0, Walk = 1, Run = 2, Jump = 3 }

#[account]
pub struct ActionState {
    pub user: Address,
    pub action: PodAction,
}
```

Notes:

- `PodAction` is the Pod companion generated by `#[pod_wrapper]` (associated consts `PodAction::Idle` ...). If you prefer the tutorial's raw `u8` (`action: u8`, values 0..3), `{ Address, u8 }` is still padding-free (33 bytes).
- `Act` does not re-derive the PDA. Since `address = action_state.user` already binds the signer to the stored user, and only this program can create `ActionState` accounts (owner + discriminator checked at load), an attacker cannot substitute a *different valid* state for the same signer except their own. If you want to force "the canonical state for this user", add `seeds = [b"action-state", user.address().as_ref()], bump` to `action_state` and declare `user` first.
- v1's `user` was `#[account(mut)]` for no reason in the action instructions; it need not be writable.
- The v1 original has no bump stored; add `pub bump: u8` if you want cheaper re-verification.

Test sketch: create for alice; `walk` signed by alice then read `PodAction::Walk` (compare `state.action == Action::Walk`); `walk` signed by bob with alice's state must fail with `ConstraintAddress` (2012).

## Shared test harness

Place in `programs/<name>/tests/common.rs` (or inline). Depends on the scaffold's `anchor-v2-testing` dev-dependency.

```rust
use anchor_v2_testing::{
    litesvm::{types::TransactionResult, LiteSVM},
    Keypair, Message, Signer, VersionedMessage, VersionedTransaction,
};
use anchor_lang::{programs::System, Id, InstructionData, ToAccountMetas};

pub fn setup() -> (LiteSVM, Keypair) {
    let mut svm = anchor_v2_testing::svm();
    svm.add_program(basic_1::id(), include_bytes!("../../../target/deploy/basic_1.so")).unwrap();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    (svm, payer)
}

pub fn send(
    svm: &mut LiteSVM,
    ix: anchor_lang::solana_program::instruction::Instruction,
    payer: &Keypair,
    extra: &[&Keypair],
) -> TransactionResult {
    let bh = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &bh);
    let mut signers: Vec<&dyn Signer> = vec![payer];
    signers.extend(extra.iter().map(|k| *k as &dyn Signer));
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &signers).unwrap();
    svm.send_transaction(tx)
}
```

Adjust the program crate name (`basic_1`) and `.so` file name per tutorial. Failures return `Err(FailedTransactionMetadata)`; assert on `format!("{:?}", err)` containing the expected `Custom(code)` string (user errors start at 6000, framework constraint errors at 2000+).

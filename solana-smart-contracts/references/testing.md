# Testing Solana Programs (Anchor v2)

Contents: [Default loop](#default-loop) · [Test shape](#test-shape) · [What to test](#what-to-test) · [Helpers and assertions](#helpers-and-assertions) · [Profiling, debugger, coverage](#profiling-debugger-coverage) · [Fuzzing](#fuzzing) · [Other harnesses](#other-harnesses) · [Gotchas](#gotchas)

## Default loop

The v2 scaffold is **Rust-first**: `anchor init` generates LiteSVM integration tests in `programs/<name>/tests/`. LiteSVM runs the compiled `.so` in-process (no validator, no RPC), so tests are fast and deterministic. `anchor test` builds, then runs `cargo test` (Anchor.toml has `skip_local_validator = true`).

```bash
anchor build              # produces target/deploy/<name>.so + IDL
anchor test               # cargo test (LiteSVM)
anchor test --skip-build  # when the .so is fresh
anchor test --profile     # per-test SBF traces + flamegraphs (target/anchor-v2-profile/)
anchor debugger [fragment]# TUI stepper over captured traces
anchor coverage           # LCOV at target/coverage/sbf.lcov
```

Always create the VM with **`anchor_v2_testing::svm()`** (not `LiteSVM::new()`): it becomes a trace-recording VM under the `profile` feature, which `--profile`, `debugger`, and `coverage` need. The program crate must have `[features] profile = ["anchor-v2-testing/profile"]` and `[dev-dependencies] anchor-v2-testing = { git = "https://github.com/otter-sec/anchor.git", rev = "2cdb58ba8fd9139942ffe235ed5c5c01072138b8" }   # not on crates.io`.

## Test shape

```rust
use {
    anchor_lang::{accounts::Account, bytemuck, programs::System, Id, InstructionData, Space, ToAccountMetas},
    anchor_v2_testing::{Keypair, Message, Signer, VersionedMessage, VersionedTransaction},
};

#[test]
fn deposit_moves_lamports() {
    let program_id = my_program::id();
    let mut svm = anchor_v2_testing::svm();
    svm.add_program(program_id, include_bytes!("../../../target/deploy/my_program.so")).unwrap();

    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();

    // Build with generated helpers. `Resolved` fills PDAs and well-known programs.
    let ix = my_program::instruction::Deposit { lamports: 1_000_000 }.to_instruction(
        my_program::accounts::DepositResolved { depositor: payer.pubkey() },
    );

    let bh = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &bh);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();
    let res = svm.send_transaction(tx);
    assert!(res.is_ok(), "{:?}", res);
}
```

- Use the **full** `accounts::X { .. }` struct (every address explicit, `System::id()` for the system program) when you want to hand-craft a malicious account list; use `XResolved { .. }` (only non-derivable accounts) for happy paths. The scaffold test uses the full struct. Non-PDA `init` accounts need their keypair among the transaction signers.
- Assert on-chain size with `<Account<my_program::state::Counter> as Space>::INIT_SPACE` and read state with `bytemuck::from_bytes::<State>(&acct.data[8..])`. For failures match `format!("{:?}", err)` against `Custom(<code>)` (user errors 6000+, constraint errors 2000+; see [anchor-v2-api.md](anchor-v2-api.md#errors)).
- PDA addresses: `my_program::accounts::Deposit::find_config_address()` (generated `find_<field>_address`), so tests cannot drift from the program's seeds.
- Instruction data: `my_program::instruction::X { .. }.data()`.
- If tests run a program built with `--arch v3`, make sure LiteSVM >= 0.13.1 and tooling versions match (see CLI notes).

## What to test

For every instruction write the happy path **and** the failures an attacker would choose. A checklist per instruction:

- **Wrong signer / missing signer** (and signer that is valid but not the authority for *this* account).
- **Wrong account substituted:** other user's account, other mint, wrong token program, wrong PDA (different seeds), account of the wrong type (valid owner, wrong discriminator), account with wrong owner (system-owned instead of program-owned).
- **Duplicate accounts:** pass the same account for two data-wrapper fields (expect `AccountBorrowFailed`: mut+mut and mut+read-only fail, read-only+read-only may succeed) and, separately, for every pair of `Signer`/`SystemAccount`/`UncheckedAccount` fields whose roles must differ (source/destination, maker/taker): those alias **without** any framework error, so the test must expect your own `constraint` error.
- **Reinitialization:** call `initialize` twice; call `init_if_needed` paths with pre-existing, attacker-shaped accounts.
- **Close and revive:** use an account after `close` within the same transaction; send lamports to a closed account and call instructions on it.
- **Arithmetic boundaries:** 0, 1, `u64::MAX`, overflow/underflow of totals, rounding direction, dust amounts.
- **State machine:** every transition from every state, including terminal states and repeated calls.
- **Authority transitions:** handover (two-step), revoked delegates, rotated admin.
- **Token specifics:** wrong decimals in `transfer_checked`, frozen account, delegate with insufficient allowance, ATA vs non-ATA token account, Token vs Token-2022 program, accounts with extensions (transfer fee, hook, permanent delegate) if accepted.
- **CPI:** wrong callee program id; account whose state changes mid-CPI; reentrant self-CPI if supported.
- **Remaining accounts:** too few, too many, wrong order, duplicates.
- **Time:** warp the clock (`svm.set_sysvar`/clock helpers in your LiteSVM version) across deadlines and epochs.
- **Size/limits:** max-capacity `Slab`/`PodVec`, `realloc` growth beyond 10 KiB, transactions near 1,232 bytes, CU consumption near limits.
- **Events:** decode and assert emitted events (logs, or inner instructions for `emit_cpi!`).
- **Error codes:** assert the specific custom error (6000 + variant, or Anchor's constraint error), not just `is_err()`. v2 does not log Anchor error names, so never assert on a name in the log text: match the numeric `Custom(code)` (`variant as u32 + 6000`).

## Helpers and assertions

- Read zero-copy state: fetch the account, skip 8 bytes of discriminator, `bytemuck::from_bytes::<State>(&acct.data[8..])`. For Borsh accounts deserialize with borsh after the discriminator. SPL accounts: no discriminator, use `anchor_spl` accessor types (`supply()`, `amount()`).
- Assert **all** side effects: lamports of payer/vault, rent-exempt balances after create, token balances on both sides, totals in state, closed accounts (data len 0, lamports 0 / absent), and *unchanged* accounts for failed calls.
- CU: read compute units from the transaction result metadata and assert a ceiling to catch regressions (and record in a benchmark table).
- Keep a small fixture library: `setup_mint`, `setup_ata`, `fund`, `send(ix, signers)`; make failures print program logs.
- Differential tests when porting: run the same scenario table against the Solidity reference outputs and compare end states.

## Profiling, debugger, coverage

- `anchor test --profile` records per-test register traces (`target/anchor-v2-profile/<test>/NNNN__txN.{regs,insns,program_id}`; CPIs get their own entries) and renders flamegraph SVGs. Use it to find where CU goes (PDA derivation, deserialization, logging, CPI count) before optimizing.
- `anchor debugger` shows the current instruction/registers, DWARF source mapping, an instruction timeline, CPI frames, and per-instruction CU. `--skip-run` reuses traces; `--gdb` uses the sbf gdb stub (much slower). "No traces found" means the tests do not call `anchor_v2_testing::svm()` or the `profile` feature is not forwarded.
- `anchor coverage` maps executed program counters to source lines and writes LCOV; run inside the program directory. Use it to find untested validation branches and error paths.

## Fuzzing

`anchor fuzz` (Crucible: coverage-guided, stateful invariant fuzzing, multi-core, crash minimization, LCOV) is documented for both v1 and v2 CLIs (v1 docs: `v2.anchor-lang.com/docs/v1/testing/fuzzing`).

```bash
anchor fuzz init <program>                                   # creates fuzz/<program>/ (Cargo.toml, rust-toolchain.toml, idls/<program>.json, src/main.rs)
anchor fuzz run <program> <test> --release [--cores 4] [--stateful] [--timeout 60]
anchor fuzz run <program> <test> --release --replay ./crashes/<test>/<crash_id>
anchor fuzz show <program> [<crash_file>]                    # list / inspect crashes; there is a minimize subcommand too
```

Good invariants: total token supply conservation, sum of user balances == vault balance (modulo fees), no instruction sequence lets a non-authority move funds, share price never decreases from a deposit, closed accounts cannot be used. Pin a `rust-toolchain.toml` as the scaffold does; fuzz harnesses run as a standalone workspace.

## Other harnesses

- **Anchor v1 projects:** use `litesvm::LiteSVM::new()` directly (no `anchor_v2_testing::svm()`), `Mollusk`, or mocha/jest; see [anchor-v1.md](anchor-v1.md#testing). v1 logs error *names*, so name matching works there; in v2 match the numeric code.

- **Mollusk** (`--test-template mollusk`): per-instruction unit-style tests without a full bank; good for CU and single-instruction checks.
- **Surfpool** (`--validator surfpool`, `[surfpool]` in Anchor.toml): local network that can fork mainnet state; use for integration against real programs/accounts (DEX, oracles, Metaplex) that you cannot cheaply reproduce in LiteSVM.
- **`solana-test-validator`** (`--validator legacy`, `[test.validator]`, `[[test.genesis]]`, cloned accounts): closest to a real cluster; slower.
- **TypeScript tests** work against the IDL but the v2 TS package is alpha; keep Rust tests as the source of truth for instruction shape.
- Devnet smoke tests before mainnet; verify deployed bytes match the build (`anchor verify`).

## Gotchas

- Tests that build the instruction by hand drift from the program's account order. Prefer generated structs.
- A passing test using `Resolved` accounts cannot catch account-substitution bugs; add tests with explicit wrong accounts.
- After `init`, rent-exempt minimums depend on size; airdrop enough lamports.
- `include_bytes!("../../../target/deploy/<name>.so")` requires `anchor build` first; stale `.so` files hide bugs. Use `--skip-build` only when sure.
- `init_if_needed`, `UncheckedAccount`, raw account access, custom entrypoints each need a dedicated test that proves the removed check is not needed or is re-implemented.

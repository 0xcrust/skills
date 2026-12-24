# Advanced patterns

## Lazy entrypoint
Worth it for very hot instructions with few accounts, or early exits.
```rust
use pinocchio::{entrypoint::{InstructionContext, MaybeAccount},
    lazy_program_entrypoint, no_allocator, nostd_panic_handler};
lazy_program_entrypoint!(process);
no_allocator!();
nostd_panic_handler!();

fn process(mut ctx: InstructionContext) -> ProgramResult {
    if ctx.remaining() != 2 { return Err(ProgramError::NotEnoughAccountKeys); }
    let MaybeAccount::Account(a) = ctx.next_account()? else {
        return Err(ProgramError::InvalidArgument); // duplicate
    };
    // ctx.instruction_data() and ctx.program_id() are available once all
    // accounts have been read.
    ..
}
```
`MaybeAccount::Duplicated(index)` must be handled explicitly.

## CU and binary size, in order of payoff
1. Fewer CPIs and PDA searches. Store bumps.
2. `no_allocator!`, no `format!`, little logging.
3. Zero-copy reads; destructure instead of looping.
4. `lazy_program_entrypoint!`, small `program_entrypoint!` account cap.
5. `unchecked` borrows and CPI, last, with a written safety argument.

Measure before and after. In the template, make and take each ran at 20k to 28k CU
(mostly CPIs and PDA searches; varies with the addresses' bumps).

## Routers and arbitrage
- Each venue adapter builds fixed arrays: data, metas, accounts.
- Split the account list into one slice per hop; check lengths before
  `split_at`, which panics.
- Measure output as destination balance after minus before, and feed that into
  the next hop. Enforce a final minimum out or profit; a zero minimum disables
  protection.
- Validate each venue's program ID and the token accounts you measure.
- Watch the limits: CPI account count, transaction size (lookup tables), CU.

## Multisig / proposal execution
- Owners as a sorted, unique tail; binary search; votes as a bitmap.
- Invalidate open proposals when owners or threshold change.
- Verify every account passed at execution matches the approved message.
- Mark executed before invoking the stored instructions.
- Sign with a vault PDA separate from the config account.

## AMMs
- Vault authority must be the pool PDA, checked at initialization.
- Do math in `u128`; round in the pool's favor; take min-out from the user.
- Track reserves internally or reconcile with vault balances, and decide what
  donations do.
- Lock minimum liquidity on the first deposit to blunt share inflation.

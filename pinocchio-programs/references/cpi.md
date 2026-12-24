# CPI

Every account a CPI uses, and the target program account, must be in the
transaction's account list.

## System (pinocchio-system 0.7)
```rust
use pinocchio_system::instructions::{CreateAccountAllowPrefund, Transfer};

Transfer { from, to, lamports }.invoke()?;              // from: system-owned
Transfer { from: pda, to, lamports }.invoke_signed(&[signer])?;

CreateAccountAllowPrefund::with_minimum_balance(
    payer, new_account, space as u64, &crate::ID, None,  // None: read Rent sysvar
)?.invoke_signed(&[signer])?;
```
`AllowPrefund` uses SIMD-0312, reported active on all clusters. An old local
validator may lack it. The helpers `create_account_with_minimum_balance*` are
deprecated in 0.7.1. To move lamports **out of** an account your program owns,
use `set_lamports`, not `Transfer`.

## Token (pinocchio-token 0.9)
```rust
use pinocchio_token::instructions::*;
use pinocchio_token::state::{Account, Mint};

TransferChecked::new(from, mint, to, authority, amount, decimals).invoke()?;
Transfer::new(from, to, authority, amount).invoke_signed(&[signer])?;
CloseAccount::new(account, destination, authority).invoke_signed(&[signer])?;
InitializeMint2::new(mint, decimals, mint_authority_addr, None).invoke()?;
InitializeAccount3::new(account, mint, owner_addr).invoke()?;
let amount = Account::from_account_view(acc)?.amount();
let decimals = Mint::from_account_view(mint)?.decimals();
```
`Account::from_account_view` returns a `Ref`; copy what you need and let it drop
before the CPI. `MintTo`, `Burn`, `Approve` etc. follow the same `::new` shape.
Multisig authorities: `with_multisig_signers`.

## Associated token account (0.6)
```rust
use pinocchio_associated_token_account::instructions::CreateIdempotent;
CreateIdempotent { funding_account, account, wallet, mint,
    system_program, token_program }.invoke()?;
```
Prefer it over `Create` so a pre-created ATA cannot block you. 0.6 also exposes
`CreateWithArgs`, which targets the proposed p-ATA (SIMD-0567); do not use it
until that is live on your cluster.

## Token-2022
- Basic instructions: `TransferChecked::new(..).invoke_with_program(program.address())?`
  accepts exactly the Token or Token-2022 ID.
- Extension instructions: `pinocchio-token-2022` (0.5.1 depends on
  pinocchio-token 0.8, so check for duplicate-type errors if mixing).
- Supporting Token-2022 means handling transfer fees (measure the received
  balance), transfer hooks (extra accounts), permanent delegate and default
  frozen state. Reject mints with extensions you do not handle.

## Hand-written CPI
```rust
use pinocchio::{cpi::invoke_signed,
    instruction::{InstructionAccount, InstructionView}};

let mut data = [0u8; 9];
data[0] = DISCRIMINATOR;
data[1..].copy_from_slice(&amount.to_le_bytes());
let metas = [
    InstructionAccount::writable(vault.address()),
    InstructionAccount::readonly_signer(authority.address()),
];
let ix = InstructionView { program_id: &TARGET_ID, accounts: &metas, data: &data };
invoke_signed::<2, &AccountView>(&ix, &[vault, authority], &[signer])?;
```
Constructors: `readonly`, `writable`, `readonly_signer`, `writable_signer`.
Take account order, flags and discriminator from the callee's source or IDL.

Runtime-sized account lists: `invoke_signed_with_bounds::<MAX, &AccountView>`,
which takes slices up to `MAX`.

`unsafe invoke_unchecked(&ix, &[CpiAccount::from(a), ..])` skips borrow checks.
Use it only when you can show no borrow of those accounts is live.

## Return data
`cpi::set_return_data(&bytes)`; `cpi::get_return_data()` gives
`Option<ReturnData>`. Verify `program_id()` before trusting it.

A callee's failure aborts the whole transaction; it cannot be caught.

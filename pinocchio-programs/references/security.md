# Security checklist

The template's tests show how to exercise several of these.

| Check | Attack if missing | How |
|---|---|---|
| Signer | anyone acts as the user | `is_signer()` |
| Owner | forged account with chosen data | `owned_by(&id)` |
| Type | one account type passed as another | discriminator + exact length |
| Address | a valid account of the wrong user or pool | derive, or compare to stored key |
| Program ID | fake token/system program receives signer rights | compare to the constant |
| Token mint and authority | vault or recipient belongs to attacker | `mint()`, `owner()` |
| Vault at creation | creator registers a vault they control, drains deposits later | require authority == PDA, or create it yourself |
| Reinitialization | state overwritten | require empty, discriminator 0 |
| Canonical bump | parallel "duplicate" accounts | derive on chain, store it |
| Duplicate accounts | two roles alias one account | compare addresses when they must differ |
| Arithmetic | wraparound | `checked_*`, `u128` products, round against the user |
| Slippage / stated terms | terms changed before the tx lands | pass min-out or expected values |
| Close | revival, stolen rent | lamports out, `close()`, fixed destination |
| Griefing | 1 lamport or a token donation blocks an instruction | AllowPrefund, idempotent ATA, never require an exact balance |

## Patterns that look fine and are not
These all occur in public example code.

- Loading state for an update with no owner check.
- `if vault.lamports() == 0 { create } else { require program-owned }`: a 1
  lamport transfer to the PDA blocks creation permanently.
- Pool initialization that checks vault mints but not vault authorities.
- Trusting that signer-seed derivation will catch a forged state account. It may
  happen to; make the owner check anyway.
- Reading a token balance at a fixed offset without checking the account's owner.
- Forwarding the user's signature to a program ID taken from the account list.

## CPI ordering
A program can be re-entered only by itself, but still: validate, then update
status flags that guard replays **before** invoking arbitrary programs (for
example, mark a proposal executed, then run its instructions). After a CPI,
re-read any balance or state you rely on.

## unsafe
- Casting `&[u8]` to a struct with `u64` fields needs alignment 8. Instruction
  data is not guaranteed to have it. Use byte arrays.
- `bool` or enum fields make some byte patterns undefined behavior. Store `u8`
  and validate.
- `borrow_unchecked_mut` on two duplicate accounts creates aliasing `&mut`.
- Slicing instruction data by a caller-supplied count: check the length first.

# Solana Program Security (Anchor v2)

Contents: [Threat model](#threat-model) · [What Anchor v2 gives you](#what-anchor-v2-gives-you) · [Vulnerability classes](#vulnerability-classes) · [Token-2022 and token-specific risks](#token-2022-and-token-specific-risks) · [Escape-hatch risks](#escape-hatch-risks) · [Checklists](#checklists) · [Tooling and process](#tooling-and-process)

## Threat model

An attacker controls: **which accounts** are passed (any address, any order, duplicates), **instruction data**, the **order and composition of instructions** in a transaction (including calling your program several times, or interleaving other programs), which **program ids** are passed for CPI targets, and timing/ordering relative to other transactions. They do *not* control: runtime ownership rules, signatures they lack keys for, or PDAs your program alone can sign for. Everything not proven by a check is attacker-chosen.

Anchor v2 is **not a substitute for review**. The framework's own docs state the safety defaults are a better baseline, not an audit. Verify the audit status of the exact Anchor revision you pin (see [../SKILL.md](../SKILL.md#versions-and-maturity-read-first)); an audit of the framework never covers your program logic.

## What Anchor v2 gives you

| Default | Closes |
|---|---|
| `Account<T>` requires `T: Pod`, `repr(C)`, no padding (compile error otherwise) | Ambiguous/uninitialized bytes in zero-copy state |
| Owner + discriminator + minimum length checked on load for `Account<T>`/`BorshAccount<T>` | Type cosplay, wrong-owner accounts |
| `Signer`, `Program<T>` (id + executable under `guardrails`), `SystemAccount` | Missing signer, arbitrary CPI target (when you use `Program<T>`) |
| Borrow tracking on data wrappers (`Account`/`BorshAccount`/`InterfaceAccount`): a second wrapper over the same account fails with `AccountBorrowFailed` | Aliased data accounts (v1's self-transfer double-credit bug). **Not** covered: `Signer`/`SystemAccount`/`UncheckedAccount`/`Program` alias freely |
| `CpiHandle` borrow-tied handles; typed CPI | Aliasing during CPI; v1's stale-after-CPI `reload()` bug class for Borsh accounts |
| `init` fails on existing accounts; `seeds`/`bump` validation | Basic re-init, seed spoofing |
| `guardrails` feature (program-id check on dispatch, `is_writable` on `load_mut`) | Misrouted instructions, writes to read-only metas |
| `#[pod_wrapper]` validated enums | Invalid discriminants from tampered bytes |

Anchor does **not** check: that an `UncheckedAccount` is anything, relationships between accounts you did not constrain, business-logic invariants, math, token semantics, oracle validity, access policy, or upgrade-authority governance.

## Vulnerability classes

**1. Missing or weak authority checks.** `Signer` alone proves *someone* signed, not that they own the thing being changed. Tie the signer to the specific account: `address = state.owner` / `token::authority = signer`. Check the *right* account's authority (not just config's).

**2. Account substitution / unconstrained relationships.** Every account must be pinned: PDA seeds, `address = stored_key`, `token::mint = mint`, `token::authority = ..`, `owner = ..`. Typical bug: a vault and a user token account for different mints, or an `UncheckedAccount` "authority" that is never compared to the stored authority. Ask of each account field: *what stops the caller passing a different one?*

**3. Type cosplay and wrong owner.** Use typed wrappers (`Account<T>`/`BorshAccount<T>`), never hand-read bytes from an unchecked account without verifying owner and discriminator. Raw access (see below) removes this.

**4. PDA pitfalls.** Non-canonical bumps (always use `bump`/stored canonical bump), seed collisions between PDA kinds (unique static tag per kind), ambiguous adjacent variable-length seeds, user-controlled seed that is too long or contains attacker-chosen delimiters, PDA used as both data and signer for unrelated CPIs, seeds that omit a discriminating key (one PDA shared across users when it should be per-user).

**5. Arbitrary CPI / program substitution.** Take `Program<T>` for the callee; for Token-or-Token-2022 flows, constrain the token program to the two known ids. Never invoke a program id taken from instruction data or an unchecked account. CPI callee receives only the privileges you pass; do not forward signer/writable privileges you do not intend to delegate (particularly PDA signers).

**6. Duplicate accounts.** Data wrappers are protected by borrow tracking, but **`Signer`, `SystemAccount`, `UncheckedAccount` and `Program` may alias each other and data accounts' addresses freely.** Any instruction where two such accounts play different roles (source vs destination, maker vs taker, fee collector vs user) needs an explicit `constraint = a.address() != b.address()` (or a stored-key comparison). Also consider `remaining_accounts` duplicates, and the self-transfer shape (same address as debit and credit) when you move lamports or balances manually. There is no `unsafe(dup)` in v2; if you hand-load an aliased account via `UncheckedAccount` + `load_mut`, you own every constraint check on it.

**7. Re-initialization and `init_if_needed`.** `init_if_needed` gives an attacker a path to pass a pre-existing account; the existing-account branch must validate *all* fields (mint, authority, discriminator, state). Prefer plain `init` and separate instructions.

**8. Closing and revival.** Use `close = dest`; it moves lamports and zeroes data. Do not close by draining lamports only; do not trust that a zero-lamport account disappears mid-transaction (it does not until the transaction ends). Instruction ordering can be adversarial: a later instruction in the same transaction can top up lamports and reuse a "closed" account that still has data. Guard closed states.

**9. Stale or unvalidated data after CPI.** v2 makes this mostly safe, but: `BorshAccount` access after `cpi_handle_mut()` panics until `reacquire_borrow_mut()`; zero-copy wrappers do not re-run load checks, so after a CPI that could close/reassign/resize the account (including reentrant self-CPI) call `revalidate_after_cpi()`. Do not cache balances across a CPI that can change them.

**10. Integer and rounding errors.** Use `checked_*` (Pod wrappers return `Option<Self>`), u128 intermediates for products, explicit rounding direction that favors the protocol, and guard divisions by zero. Release profile `overflow-checks = true`. Validate that amounts are non-zero and within bounds; handle "dust" outcomes (shares == 0).

**11. Share/price manipulation (vaults, AMMs, lending).** Raw token-account balance as accounting is donation-manipulable; first-depositor inflation; manipulable spot prices in the same transaction; sandwiching without slippage bounds. Track internal accounting, add virtual offsets/minimums, take `min_out`/`max_in` from the caller, and read oracles with staleness + confidence checks and an allowlisted oracle account.

**12. Oracle and sysvar trust.** Pin the oracle account address (stored in config, `address = config.oracle`), check publish time/slot freshness and confidence/deviation, handle decimals/exponents. `Clock` timestamp is validator-estimated; never use it for high-precision ordering. `Instructions` sysvar introspection: validate program ids and indices, handle multiple matching instructions.

**13. Transaction-level composition.** Programs must be correct under any instruction sequence in a transaction (your instruction twice, before/after other programs, with attacker-chosen CPI). Do not assume "init happened earlier" or "this account will be deleted after lamports hit zero." Avoid cross-instruction assumptions without explicit state checks. Flash-loan-style patterns need an explicit end-of-transaction check (inspect the instruction list via `Instructions` sysvar or enforce repayment inside one instruction).

**14. DoS via unbounded growth or compute.** Unbounded per-user creation into a shared list, large `Vec`s, loops over caller-controlled lengths, `remaining_accounts` of unbounded length, many CPIs. Cap sizes, paginate, and keep per-entity state in separate PDAs.

**15. Griefing through shared accounts.** An attacker can write a hot shared account (fee market, contention) or front-run initialization. Make PDAs per-user so one party cannot block another; make initialization safe if front-run (derive from signer, or restrict to a known authority).

**16. Admin/upgrade power.** Upgrade authority = unbounded power. Multisig it, timelock it, or finalize after review. List admin-callable instructions and the damage from compromised keys. Two-step admin handover. Pause paths must not trap user funds unless intended.

**17. Rent and lamport handling.** Rent-exempt minimum when creating or shrinking accounts; withdraws from PDA vaults must not drop below rent-exempt balance unless closing; lamports can be donated to any account, so never equate `lamports()` with "deposited amount" for logic that matters.

**18. Decimals and units.** Always `transfer_checked`/`mint_to_checked`; validate decimals against the mint; convert units explicitly (base units vs UI units); do not assume 6 or 9 decimals.

**19. Upgrade and layout migration.** Changing a zero-copy struct breaks every existing account. Version the layout, reserve bytes, write migrations, and test old-layout accounts against new code.

**20. Signature verification.** Ed25519/secp256k1 precompile checks must verify *which message, which key, which instruction index*. Prefer requiring the actual signer on the transaction.

## Token-2022 and token-specific risks

If you accept `InterfaceAccount<Mint>`/`InterfaceAccount<TokenAccount>` (Token-2022), arbitrary extensions are in play unless you restrict them:

- **Transfer fee:** received amount < sent amount; accounting must use balance deltas or reject fee mints.
- **Transfer hook:** arbitrary program called on transfer, extra accounts required, potential reentrancy-like behavior and failures; reject unless intended.
- **Permanent delegate:** a delegate can move/burn any holder's tokens, including your vault's; reject for custody mints.
- **Freeze authority / default-frozen state:** transfers can fail or lock your vault; check before accepting a mint.
- **Mint close authority, non-transferable, confidential transfer, pausable:** each changes semantics; allowlist the extensions you support (`get_extension::<T>()`).
- **Program confusion:** validate the token program account (`token::token_program`, `mint::token_program`) and constrain unchecked token-program accounts to the two known ids.
- High-level `init` covers only the legacy token program; Token-2022 extension setup uses lower-level APIs and needs dedicated tests.
- Legacy risks too: mint authority and freeze authority control (who can mint/freeze your token), ATA vs arbitrary token accounts, delegates on source accounts, close authority on token accounts.

## Version notes: v1 footguns and their v2 status

From the v1 docs' security section ([anchor-v1.md](anchor-v1.md#security-notes-specific-to-v1)):

| v1 footgun | v2 status |
|---|---|
| **Generic `#[account]` types share a discriminator** (`State<u64>` deserializes from `State<u128>` bytes with unchecked trailing data) | Still applies to any generic account struct; use distinct structs/discriminators or a stored type tag |
| **All-zero account discriminators are rejected** (a zeroed discriminator is indistinguishable from a fresh account) | Keep custom account discriminators non-zero; `zeroed` init relies on the same property |
| **Borrowed data in account types / `Cell<Option<&'info T>>`** under 1.0's simplified `Context` lifetimes | v2 has no `'info`; same principle: account types own their data |
| **Duplicate mutable accounts blocked by default (`dup` opts out)** | v2: no `dup`; data wrappers fail via borrow tracking, other wrappers alias freely (class 6 above) |
| **`realloc` shrinking sends all excess lamports to `realloc::payer`** (v1) | Do not shrink accounts that hold extra lamports (vaults); account for it in v2 `realloc` too |
| **Stale data after CPI** (`reload()` forgotten) | v2: borrow rules and `revalidate_after_cpi()`; zero-copy reads are live |
| **Verifiable builds** (`anchor build --verifiable`, `anchor verify`; images on Quay for v1.0.2+) | Same workflow; check the tool for your version |
| **Event logs truncated by RPC providers** | `emit_cpi!` (feature `event-cpi` in v1; always available in v2) or Geyser gRPC |

## Escape-hatch risks

| Feature | What it removes |
|---|---|
| `UncheckedAccount` | All validation; add `address`/`owner`/`seeds`/`constraint` and a `/// CHECK:` comment explaining why safe |
| Aliasing via `UncheckedAccount` + manual `load_mut` | The second field's `has_one`/`seeds`/`address`/`constraint` checks (a manual load runs none) |
| `init_if_needed` | Single-initialization guarantee |
| `remaining_accounts` | IDL metadata, resolution, duplicate checks; validate each account manually |
| Raw account access (`view()`/`borrow_unchecked_mut`) | Typed validation and borrow tracking; undefined behavior if two `&mut` alias |
| Custom entrypoint / fast path | **All** generated `TryAccounts` checks for that discriminator (count, owner, writable, signer, length, PDA, address, borrow tracking) |
| `#[discrim = N]` | Nothing, but discriminator is now part of the ABI across client/IDL/entrypoint |
| `default-features = false` (no `guardrails`) | Diagnostic checks that catch caller bugs |
| `const-rent` | Runtime rent formula (stale constants if the formula changes; rebuild/redeploy) |
| `compat` | Nothing safety-related, but `debug!` allocates (CU) |
| Shipping `idl-build` | Size/attack surface: never include in deployed SBF |
| Upgradeable deploy | Immutability; decide on authority |

For each hatch in use, require: a written reason, a benchmark/measurement, a negative test proving the missing check is not needed or has been re-implemented, and reviewer sign-off.

## Checklists

### Program

- [ ] Every account in every accounts struct is pinned (seeds / `address` / stored key / `owner` / `token::*`); no free-floating `UncheckedAccount`
- [ ] Every authority is a `Signer` tied to the specific state being changed, or a validated PDA signer
- [ ] CPI targets are `Program<T>` (or constrained ids); no forwarded privileges beyond intent
- [ ] PDA seeds unique per kind, array-form where clients need them, canonical bumps stored and verified
- [ ] `init` used (not `init_if_needed`) unless idempotency is intended and all existing-account fields are validated
- [ ] Close paths use `close`; closed/terminal states cannot be revived or re-entered
- [ ] Math is checked, rounding direction is explicit, zero/dust cases handled
- [ ] Token operations use `transfer_checked`/`*_checked`, validate mint and authority, handle Token-2022 extensions or reject them
- [ ] No reliance on raw balances for accounting where donations matter
- [ ] State machine transitions enforced and tested
- [ ] Unbounded growth/iteration eliminated or capped
- [ ] Oracle accounts pinned and checked for staleness/deviation
- [ ] Post-CPI access follows the wrapper rules (`reacquire_borrow_mut` / `revalidate_after_cpi`)
- [ ] Events emitted for auditable changes (`emit_cpi!` where replay guarantees matter); error codes never renumbered
- [ ] Layout versioned with reserved bytes; migration plan documented
- [ ] Admin keys, pause, and upgrade authority policy documented; multisig/timelock chosen
- [ ] Production build: `idl-build` off; feature set deliberate; tests/fuzzing ran on the exact feature set shipped

### Tests and process

- [ ] Negative tests for each class above (wrong signer, wrong account, duplicates, reinit, close/revive, boundaries)
- [ ] CU measured per instruction; transaction size verified for realistic account counts
- [ ] Coverage reviewed for validation branches (`anchor coverage`)
- [ ] Fuzzing/invariants for value-bearing programs
- [ ] Verified build published (`anchor build --verifiable`, `anchor verify <id>`); deployed hash matches
- [ ] Devnet rehearsal including upgrade and (if used) migration flows

### Client-side

- [ ] Simulate before sending; show exact token/lamport deltas
- [ ] Verify program ids and cluster before signing
- [ ] Use `finalized` commitment before releasing goods or recording settlement
- [ ] Rebuild transactions with a fresh blockhash on expiry; handle priority fees and compute-limit instructions

## Tooling and process

- Static/lint: `cargo clippy`, Anchor's safety-comment lint (for `UncheckedAccount`; `skip-lint` setting exists, avoid), Solana-focused static analyzers (e.g. Sec3/Soteria-class tools, Trident-style fuzzers) where compatible with v2.
- Dynamic: LiteSVM negative tests, coverage, fuzzing/invariants ([testing.md](testing.md)).
- Review: independent audit of **your program at a specific commit**; track audited-through commit vs deployed commit; re-audit after material changes.
- Operations: monitor program accounts and admin transactions; keep an incident runbook (pause, upgrade, key rotation); consider a bug bounty before large TVL.
- Verified builds and published IDLs let others check what is deployed.

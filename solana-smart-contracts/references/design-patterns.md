# Designing Solana Programs: Account-First Patterns

Read after the mental model in [../SKILL.md](../SKILL.md). Contents: [Design questions](#design-questions) · [Addressing and PDAs](#addressing-and-pdas) · [PDAs as key/value](#pdas-as-a-keyvalue-store) · [Authority design](#authority-design) · [Layout choices](#layout-choices) · [Lifecycle](#lifecycle) · [Contention and scaling](#contention-and-scaling) · [Four PDA roles](#four-canonical-pda-roles) · [Patterns catalog](#patterns-catalog) · [Budgets](#budgets) · [Account layout as API](#account-layout-is-your-public-api) · [Upgrades and admin](#upgrades-and-admin) · [Anti-patterns](#anti-patterns)

The unit of design is the **account**, not the function. A good design makes the safe instruction the only expressible instruction: every account an instruction accepts is pinned to a known address, owner, type, and relationship, so the caller has no freedom to substitute.

> Design guidance is version-independent. Code snippets are Anchor v2; for v1 syntax see [anchor-v1.md](anchor-v1.md) (v1 accounts are Borsh by default, so `AccountLoader`/`zero_copy` is the zero-copy path, and `Account<'info, T>` needs `space = 8 + ...`).

## Design questions

Work through these before any code (short answers are fine):

1. What are the entities? For each: how many can exist, who creates them, who can change them, when do they die?
2. For each instruction: which accounts does it take, which are signers, which are writable, and *how is each one proven to be the right one*?
3. Which accounts does every user write? (Hot accounts; see [Contention](#contention-and-scaling).)
4. Which other programs are called (CPI), with whose authority?
5. Maximum sizes, rent cost, and what happens at the limit?

## Addressing and PDAs

**What a PDA is for:** a deterministic, collision-resistant address derived from `(seeds, program_id)` with no private key. Use PDAs for (a) per-key state (the Solidity `mapping`), (b) singletons (config, global state), (c) program-controlled authorities and wallets (vault authority, mint authority).

Rules:

- **Seed hygiene.** Start every PDA type with a unique static tag (`b"position"`). Two PDA types in one program must never be able to produce the same seed list. Each seed <= 32 bytes; hash longer strings (e.g. names) first.
- **No ambiguous concatenation.** Adjacent variable-length seeds can collide (`["ab","c"]` vs `["a","bc"]`). Prefer fixed-length seeds (addresses, u64 big/little-endian bytes, hashes) after the tag, or put variable-length data last.
- **Canonical bump.** Let `bump` find it at `init`, store it in the account, and verify with `bump = account.bump` afterward (skips the search; cheaper). Never accept a user-supplied bump.
- **Array-form seeds** (`seeds = [b"vault", authority.address().as_ref()]`) give the IDL enough metadata for clients to auto-derive the address and for `Resolved` account structs to fill it in. Expression-form seeds (`seeds = Vault::seeds(...)`) validate at runtime but are opaque to clients. All-literal seeds are resolved at macro time (free at runtime).
- **Seed choice encodes uniqueness and access.** `["position", owner, market]` = one position per (owner, market). `["order", market, order_id]` = ids you must allocate. Choose the seeds so that "can this exist twice?" has the answer you want.
- **Cross-program PDAs:** `seeds::program = other_program.address()` validates a PDA owned by another program.
- **PDA as signer:** the program reconstructs `[seeds..., &[bump]]` and attaches it with `CpiContext::with_signer`. A PDA signs only for the program that derived it.

### PDAs as a key/value store

The most useful mental model for EVM and general developers: **your program's data store is the PDA system.** The *key* is the seed list (a deterministic address derived from `(seeds, program_id)`); the *value* is the account's data (a struct you define). The same seeds always give the same address, so anyone (clients, other programs) can find a record without an index. PDAs are off-curve, so they never collide with real wallet keys. Design the seeds as you would design a database primary key.

Seed-design recipe:

1. **Name the record** (`"review"`, `"offer"`, `"position"`): the unique static tag.
2. **Add the identity of the owner** (usually the wallet's address) whenever the record belongs to someone. This is what makes "one record per user" automatic and stops a stranger from squatting the address another user needs.
3. **Add the discriminating fields** that make the record unique in your domain (`mint`, `market`, a film hash + year, a caller-chosen id). If two things must not coexist, they must derive the same seeds; if they may coexist, a field must differ.
4. **Keep each seed <= 32 bytes**; hash longer inputs client-side (e.g. a film title) and pass the 32-byte hash as an instruction argument.
5. **Scope caller-chosen ids by the owner** (`["offer", maker, id_u64_le]`). An id only has to be unused *within that maker's namespace*, so nobody else can burn or front-run your ids.
6. **Document the seeds** (constants exported with `#[constant]`, generated `find_<field>_address` helpers): clients cannot read anything until they can derive the address.

Not every account must be a PDA. Keypair-created accounts (the tutorial `init` with no seeds) are fine when you do not need deterministic lookup; PDAs are required when the program must sign for the address or when clients must find the record from known inputs.

## Authority design

| Need | Pattern |
|---|---|
| Admin-only instruction | `config` account stores `admin: Address`; instruction has `#[account(address = config.admin)] pub admin: Signer` (declare `config` first) |
| Per-account owner | Account stores `owner`; instruction requires `Signer` with `address = position.owner` |
| Program-controlled funds | Token/SOL account owned by (or whose token authority is) a **separate authority PDA**; instruction signs CPI with that PDA's seeds |
| Delegated action by a third party | SPL delegate (per token account), or a PDA-gated "delegation" account the owner created and can revoke |
| Multi-party admin | Store a signer set + threshold in an account (`PodVec<Address, N>`) or use an external multisig (Squads) as the admin address |
| Two-step handover | `pending_admin` field; `propose_admin` by admin, `accept_admin` signed by pending |

Principles:

- Authority is always "an account signed" or "a PDA I derive." There is no ambient caller.
- Keep **data** accounts and **signing** PDAs separate. A PDA that is both a data account and an authority for unrelated CPIs widens blast radius and creates duplicate-account edge cases.
- Prefer authority addresses stored in state over hard-coded constants (constants require a redeploy to rotate).
- Every instruction that spends or mutates on someone's behalf must tie the signer to the specific account being mutated, not merely require *a* signer.
- Do not use a program-derived "signer" that any caller can cause to sign for arbitrary targets. If a PDA can sign CPIs whose accounts/amounts the caller controls, validate those accounts.

## Layout choices

| Data shape | Wrapper | Notes |
|---|---|---|
| Fixed fields, hot path | `Account<T>` | Zero-copy, `[8 disc][repr(C) T]`, `T: Pod`, no padding, exit is a no-op. Use `PodU16/32/64/128`, `PodI*`, `PodBool`, `#[pod_wrapper]` enums |
| `Vec`, `String`, payload enums | `BorshAccount<T>` (`#[account(borsh)]`) | Deserialize on load, serialize on exit (costlier); size with `#[derive(InitSpace)]` + `#[max_len]`; `realloc` for growth |
| Header + bounded list of Pod items | `Slab<H, Item>` | `[disc][H][len:u32][pad][Item; capacity]`; `try_push/pop/iter`; order books, ledgers, ring buffers |
| Small fixed-capacity list | `PodVec<T, MAX>` | `[len:u16][T; MAX]`; `T` alignment-1; prefer `try_*`/`.validate()` on untrusted bytes |
| SPL Token/Mint state | `Account<TokenAccount>` / `Account<Mint>` (legacy) or `InterfaceAccount<_>` (Token or Token-2022) | No Anchor discriminator; owned by the token program |

Guidance:

- **Pod rules:** fixed size, `#[repr(C)]`, no padding holes (compile error otherwise). Native `u64` is fine when its offset is 8-aligned; alignment-1 `PodU64` removes the question. Booleans: `PodBool`. Enums: `#[pod_wrapper]` so a corrupted discriminant byte panics instead of becoming UB.
- **Reserve space deliberately.** Zero-copy accounts cannot change layout without a migration. Add a `version: u8` and, where evolution is likely, reserved bytes (`_reserved: [u8; N]`). A larger account costs more rent and does not need to be fully used.
- **Size budget:** rent for N bytes is `(N + 128) * lamports_per_byte`; get the per-byte rate from the RPC. Large accounts also increase load cost for every transaction that references them.
- **Realloc:** `realloc = expr`, `realloc_payer`, `realloc_zero`. Growth capped at 10 KiB per instruction. `BorshAccount` + realloc: remember the discriminator (8) and borsh length prefix (4 for `Vec`) in the size formula.

## Lifecycle

- **Create once.** `init` fails if the account exists, which is the Solana equivalent of a constructor guard. For singletons, a fixed-seed PDA gives "exactly one" for free. Avoid `init_if_needed`: it adds a re-initialization surface. If you must (idempotent ATA creation), the existing-account branch still validates constraints (e.g. `token::mint`, `token::authority`); add your own checks for anything else.
- **Close properly.** `close = destination` transfers all lamports and zeroes the data on successful exit. Never "close" by only zeroing lamports and assuming deletion: within a transaction the account lives on, and an attacker can revive it with a rent top-up in a later instruction. Zero/mark the data (the `close` constraint does) and be wary of instruction-order assumptions (instructions in a transaction can be arranged adversarially).
- **State machines.** Encode lifecycle as an explicit status field (`Open/Settled/Cancelled`) with `#[pod_wrapper]` and check the transition in the handler; make terminal states unrecoverable.
- **Dependents.** If account A references B by address, decide what happens when B closes (block closing while referenced, or make A's accessors tolerate it).

## Contention and scaling

- Writers to the same account serialize, and fee markets price **per writable account**. A global `total_volume` updated by every trade makes every trade contend.
- Prefer **per-user/per-entity accounts**; compute aggregates off-chain from events/accounts, or maintain them lazily (e.g. epoch snapshots, per-shard counters summed on read).
- **Fee markets are local, so contention is also a cost.** Every transaction names the accounts it writes; priority-fee competition happens among transactions that write the *same* accounts. A popular mint or a hot pool raises fees for transactions touching those accounts while unrelated transactions stay cheap, so the fee pressure your users feel comes mostly from **your own** hot accounts. Spreading frequently written state across more accounts lowers it. To estimate a priority fee for a flow, query `getRecentPrioritizationFees` with the writable accounts the transaction will lock (that is how the RPC filters samples). Base fee: 5,000 lamports per signature (half burned, half to the validator) plus an optional priority fee per compute unit.
- **Read-only is free parallelism.** Mark accounts non-`mut` whenever they are only read (config, oracle, mint).
- **Shard hot singletons** (N counter PDAs selected by `hash(user) % N` or a round-robin index) when an aggregate must be on-chain.
- **Batch in the transaction, not the contract.** Multiple instructions in one transaction give atomic multi-step flows (create ATA, transfer, call program) without a custom batching contract. Watch the 1,232-byte limit; use address lookup tables (v0 transactions) for many accounts.

## Patterns catalog

**Config singleton.** `["config"]` PDA, `admin`, parameters, `bump`, `version`. Read-only for most instructions; writable only in admin instructions.

**Per-user state.** `["user", owner]` PDA created lazily by the user (`init`, `payer = user`). User pays rent; refunded on `close`.

**Escrow / order.** `["escrow", maker, seed_u64_le]` PDA holds terms (mints, amounts, maker). Funds sit in a token account whose authority is an escrow-authority PDA. Take = validate maker/mint accounts against stored terms, transfer both legs with `transfer_checked`, close escrow and vault to the maker. Always bind every account to the stored terms (`address = escrow.maker`, `token::mint = escrow.mint_b`).

**Token vault.** Mint `M` -> `["vault", M]` token account (init with `token::mint = mint, token::authority = vault_authority`), `["vault-authority", M]` PDA as authority. Use `transfer_checked` with the mint and decimals. Track accounting in your own state when you cannot trust raw balances (donations can inflate token-account balances; see vault math in [porting-evm.md](porting-evm.md#erc4626-tokenized-vaults)).

**Program-minted token / receipt.** Mint PDA `["mint"]` with a *separate* `["mint-authority"]` PDA as `mint::authority`. Mint with `mint_to_checked` signed by the authority PDA.

**Registry with bounded list.** Header + `Slab<H, Item>` for small ordered collections (order book levels, whitelists). Cap capacity explicitly; handle full (`try_push` error) as a normal failure path. For unbounded sets, use one PDA per member and a counter/ID allocator.

**Allowlist / membership.** A PDA per member `["member", group, address]`; existence is membership (validate with `seeds` + `bump`). Cheaper and more parallel than a `Vec` of addresses.

**Oracle-style hot writer.** One writer, many readers: single feed account written by one authority; readers pass it read-only. If compute is critical, see `#[discrim = N]` and the custom-entrypoint/raw-access hatches in [anchor-v2.md](anchor-v2.md#performance-hatches).

**Shared validation.** `Nested<AdminGate>` to reuse a block of constraints across accounts structs without consuming extra account slots.

**Timelock / delayed action.** Account storing `execute_after: i64` (from `Clock`), `proposer`, payload hash; execute checks time and signer. Store the deadline explicitly; do not infer it from account existence.

**Pause switch.** `paused: PodBool` in config; every state-changing instruction asserts `!config.paused`. Decide who can unpause and whether withdrawals stay allowed while paused.

### Four canonical PDA roles

Most programs are built from these four roles; classify every account you plan into one of them.

| Role | Example | Seeds | Data | Why it works |
|---|---|---|---|---|
| Per-owner asset record | Associated Token Account (token balance of a wallet) | wallet + mint (+ token program) | the balance | One canonical place to look up a holding; balances live in separate accounts so transfers run in parallel |
| Per-user / per-item program data | Movie review: one review per (reviewer, film, year) | `["review", reviewer, film_hash, year_le]` | review text + rating | The seeds *are* the uniqueness rule: one review per user per film, users update in parallel without blocking each other |
| Program config | Admin, fees, feature flags, paused switch, allow-list | `["config"]` | config struct | Change parameters with an admin-gated instruction instead of redeploying; unrelated state is never blocked by config updates |
| PDA that owns tokens | Swap/escrow offer | `["offer", maker, offer_id_le]` | wanted mint + wanted amount (+ bump) | The PDA (or a separate authority PDA) owns a token account; the program signs with the seeds to release funds |

Run `initialize_config` once at deployment and set the authority immediately; before it runs, nobody can use the config-gated instructions, and if initialization is open, whoever calls first becomes admin, so restrict who may call it.

Allow-lists: a handful of keys can live inside the config as a bounded `PodVec<Address, N>` (cheap to check, capped); an open-ended list must be **one PDA per member** (`["member", group, address]`, existence = membership), never an unbounded `Vec` in a shared account.

One-per-user movie-review shape (v2; compile-check before use):

```rust
#[derive(Accounts)]
#[instruction(film_hash: [u8; 32], year: u16)]
pub struct AddReview {
    #[account(mut)]
    pub reviewer: Signer,
    #[account(
        init, payer = reviewer, space = 8 + Review::INIT_SPACE,
        seeds = [b"review", reviewer.address().as_ref(), film_hash.as_ref(), &year.to_le_bytes()],
        bump
    )]
    pub review: BorshAccount<Review>,
    pub system_program: Program<System>,
}

#[account(borsh)]
#[derive(InitSpace)]
pub struct Review {
    pub reviewer: Address,
    #[max_len(280)]
    pub text: String,
    pub rating: u8,
    pub bump: u8,
}
```

A second `add_review` for the same reviewer/film/year fails because the PDA already exists, with no extra code.

## Budgets

- **Compute:** 200k CU default per instruction, 1.4M per transaction (request with the compute-budget program). Measure with `anchor test --profile`; do not guess. Typical drivers: PDA derivation (avoid by storing bumps / literal seeds), Borsh (de)serialization (prefer zero-copy), logging (`msg!` with formatting), CPI count.
- **Transaction size:** 1,232 bytes legacy/v0 (4,096 with the v1 format). 32 bytes per distinct account, 64 bytes per signature. Many-account flows need address lookup tables.
- **CPI depth:** 5 (top-level + 4); a deeply composed flow can hit it. SIMD-0268 raises it to 9 when active.
- **Account data:** 10 MiB max per account; +10 KiB growth per instruction.
- **Fees:** 5,000 lamports per signature base; priority fee = CU limit x price. Sponsored fees: any account can be fee payer (no paymaster needed).

## Account layout is your public API

An EVM client calls `balanceOf(addr)` on a contract; a Solana client must already know **which account holds the data**, then fetch it (`getAccountInfo` / `getMultipleAccounts`, or `getProgramAccounts` with a `memcmp` filter on a field offset after the 8-byte discriminator). So the account layout is part of your application's design and interface:

- Choose seeds so clients can derive every address from inputs they already have (wallet, mint, market id). If a client needs a search, you probably need a different seed or an index account.
- Export seed tags and constants (`#[constant]`), ship the IDL, and use the generated `find_<field>_address` helpers in tests and clients so the program and clients cannot drift.
- Put fields you will filter on (owner, mint, status) at stable, early offsets in zero-copy layouts.
- Prefer many small reads of known PDAs over scanning; scans do not scale and are rate-limited by RPC providers.
- Events are logs (which providers may truncate), not a queryable event store: plan for streaming/indexing (webhooks, gRPC) or `emit_cpi!` for anything an indexer must never miss.

## Upgrades and admin

- Program code: upgradeable by default. Choose and document: authority in a multisig; or finalize (`--final`) once stable. Frozen programs cannot be fixed, so only finalize after review/audit.
- Account layout evolution: reserve bytes + `version`; write a migration instruction that reads old layout (by version) and writes the new; use `realloc` only for Borsh accounts or via careful manual resize.
- Admin power is a trust assumption: list every instruction an admin can call and what damage a compromised admin key causes. Prefer two-step handover and multisig admin.
- IDL: publish on-chain or ship `target/idl/*.json`; alpha IDL shapes may change between commits.

## Anti-patterns

- Global mutable singleton written by every user.
- Unbounded `Vec` in a shared account (size cap, CU cost, griefing).
- Trusting a passed-in account because its address "looks right" (always pin via seeds/`address`/stored key).
- A data PDA that doubles as a general-purpose signer.
- `init_if_needed` for convenience; `UncheckedAccount` with no constraint; `remaining_accounts` without validation.
- Using raw token-account balances as accounting for share/price math (donation attacks).
- Recomputing PDAs every call instead of storing the canonical bump.
- Hard-coding admin keys that cannot rotate.
- Copying Solidity control flow (`for` over a list of users) instead of redesigning around per-entity accounts and client-side orchestration.

## Further reading

- Helius, "What are Solana PDAs?" (helius.dev/blog/solana-pda): PDAs as a key/value store; the four canonical roles above (token balances, per-user data, config, token-owning PDAs).
- Alchemy, "EVM vs SVM: a developer's guide" (alchemy.com/overviews/evm-vs-svm): account model, parallel execution, local fee markets; see also [porting-evm.md](porting-evm.md).

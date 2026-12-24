# Porting Solidity / EVM Contracts to Solana (Anchor v2)

Contents: [Porting method](#porting-method) · [Concept map](#concept-map) · [Pattern conversions](#pattern-conversions) · [Mapping keys to seeds](#mapping-keys-to-seeds-worked-example) · [Off-chain changes](#off-chain-and-ecosystem-changes) · [Token and standard mappings](#token-and-standard-mappings) · [ERC4626 tokenized vaults](#erc4626-tokenized-vaults) · [Worked example: voting](#worked-example-voting) · [Things that have no equivalent](#things-that-have-no-equivalent) · [Source-material cautions](#source-material-cautions)

**Do not translate line by line.** A Solidity contract bundles code, storage, access control, and token logic at one address. On Solana, decompose it into: (1) a program (logic), (2) the data accounts it owns, (3) shared programs you reuse instead of rewriting (Token Program, ATA, System), and (4) client-side orchestration (batching, reads). The question is never "what is the Rust for this function" but "which accounts does this function touch, and how are they proven."

## Porting method

1. **Inventory the contract's state** (every storage variable, mapping, array) and classify: singleton config, per-key state (mapping), unbounded list, token balances/supply, derived/view-only.
2. **Replace tokens by standards.** If the contract *is* an ERC20/721/1155, you likely write no token code: create mints under the Token Program (or Token-2022 / Metaplex). If it *holds or moves* tokens, use token accounts and CPI.
3. **Map state to accounts:** singleton -> fixed-seed PDA; mapping(k => v) -> PDA per `k`; array -> PDA per element with an ID/counter or a bounded `Slab`/`PodVec`; balances -> token accounts.
4. **Map each external/public function to an instruction** with an explicit accounts struct. `view`/`pure` functions mostly disappear (clients read accounts).
5. **Replace `msg.sender`/modifiers with signer and address constraints.**
6. **Re-derive security assumptions.** Reentrancy guards mostly vanish; account-substitution, signer, owner, duplicate-account, CPI-target, close/reinit, decimals, and stale-after-CPI checks appear. Walk [security.md](security.md).
7. **Re-do economics:** gas -> CU + signatures + priority fee; storage -> refundable rent deposit; `payable` -> explicit SOL/token transfer instruction.
8. **Test with differential cases** from the original test suite, plus Solana-specific negative tests ([testing.md](testing.md)).
9. **Plan the off-chain stack** (it changes too): clients read accounts, not contract functions; events become logs plus an indexer; tests, CI and libraries differ. See [Off-chain and ecosystem changes](#off-chain-and-ecosystem-changes).

## Concept map

| EVM | Solana / Anchor v2 |
|---|---|
| Contract (code + storage) | Program (stateless) + data accounts it owns |
| Storage variable (singleton) | Fixed-seed PDA, e.g. `["config"]`, `Account<Config>` |
| `mapping(K => V)` | PDA per key; seeds `[b"tag", key...]`; account holds `V` |
| `mapping(K1 => mapping(K2 => V))` | PDA with seeds `[b"tag", k1, k2]` |
| `T[] public items` | PDA per item `[b"item", parent, index_u64_le]` + counter, or bounded `Slab<H,Item>`/`PodVec<T,MAX>` |
| `struct` in storage | `#[account]` struct (Pod, zero-copy) or `#[account(borsh)]` |
| `enum` | `#[pod_wrapper] #[repr(u8)] enum` (zero-copy) or Borsh enum |
| `string` / `bytes` in state | `BorshAccount` with `#[max_len]`; or fixed `[u8; N]`/`PodVec<u8, N>` |
| `constructor` | `initialize` instruction using `init` (fails if it exists); guard who may call it |
| `msg.sender` | A `Signer` account; check `address = state.owner` |
| `onlyOwner` / roles / modifiers | `address = config.admin` + `Signer`; `Nested<AdminGate>`; `#[access_control]` for arg-dependent guards; role -> PDA per (role, member) or stored key |
| `require(cond, "msg")` / `revert CustomError()` | `require!(cond, MyError::X)` with `#[error_code]` |
| `event` / `emit` | `#[event]` + `emit!`; `emit_cpi!` when indexers need log-truncation immunity |
| `view` / `pure` | Client-side reads of account data (decode with the IDL); or simulate a transaction |
| `payable` / `msg.value` | An explicit `system_program::transfer` CPI from payer in the same instruction, validated against the amount arg |
| `address(this).balance` | `vault.lamports()` on a vault account |
| `block.timestamp` / `block.number` | `Clock` sysvar (`unix_timestamp`, `slot`); note timestamp is validator-estimated |
| `external` call to another contract | CPI with a pinned `Program<T>`; all callee accounts passed by the caller |
| `delegatecall` | None. Use CPI + PDA signer; upgrade by redeploying the program |
| `selfdestruct` | `close = dest` on specific accounts; program closure is separate (`solana program close`) |
| Proxy upgrade (EIP-1967) | Native upgrade authority (programs upgradeable by default); `--final` to freeze; multisig the authority |
| `keccak256` | `sha256`/`keccak` syscalls in pinocchio; Anchor discriminators use sha256 |
| `ecrecover` / EIP-712 signatures | Ed25519 signatures; verify via the Ed25519 program + `Instructions` sysvar introspection, or just require the party to sign the transaction |
| Gas, gas limit, gas price | Compute units (200k default / 1.4M max), 5,000 lamports/signature, optional priority fee |
| Storage gas | Refundable rent deposit; `close` returns it |
| Nonce | Recent blockhash (~150 blocks) or durable nonce |
| `nonReentrant` | Runtime blocks `A -> B -> A`; instead validate accounts and CPI targets |
| Multicall | Multiple instructions in one transaction (atomic) |
| ERC4337 paymaster / EIP-7702 | Fee payer can be any signer; multiple signers/instructions native. Custom signing policy needs a wallet program signing via PDA |
| Etherscan verification | Verified builds (`anchor build --verifiable`, `anchor verify`) |
| Reading state: call a view function on the contract (`balanceOf`, viem `readContract`) | Client **fetches the specific account** that holds the data (`getAccountInfo`/`getMultipleAccounts`; token balance = read the token account, not the Token Program). Account layout is part of your API |
| Contract enforces ownership/access itself | Runtime enforces that only the owner program writes an account's data, which removes some hand-written access control; **authorization is still yours** (signer + stored-authority checks) |
| Global base fee, one fee market | Per-signature base fee + priority fee competing only among transactions writing the same accounts (local fee markets) |

## Pattern conversions

**`mapping(address => uint256) balances`**

```rust
#[account] pub struct Balance { pub amount: PodU64, pub bump: u8 }

#[account(init, payer = user, seeds = [b"balance", user.address().as_ref()], bump)]
pub balance: Account<Balance>,
```

Reads move to the client (fetch the PDA). Cross-user iteration is not possible on-chain: index off-chain or restructure.

**`onlyOwner`**

```rust
pub config: Account<Config>,                         // declare first
#[account(address = config.owner)] pub owner: Signer,
```

**`constructor(args)`** -> `initialize(ctx, args)` with `init` on the config PDA. Because anyone can call any instruction, decide who may initialize: require a specific deployer key (stored constant, or the upgrade authority via program-data check), or make initialization harmless if front-run (derive everything from the signer's key so a front-runner only creates their own instance).

**Loops over users/items** (`for (i = 0; i < users.length; i++)`): do not port. Options: per-entity accounts with the client batching one instruction per entity; a bounded `Slab` with a hard cap and pagination arguments; off-chain computation with on-chain verification.

**Allowance flow (`approve` + `transferFrom`)**: Token Program delegate (`approve` a delegate on a token account, one delegate per account, amount-limited), or restructure so the user signs the transfer in the same transaction. There is no operator-for-all (`setApprovalForAll`) equivalent; marketplaces approve a PDA delegate per token account or use escrow.

**`safeTransfer` receiver callbacks (`onERC721Received`)**: none. Transfers go to an existing token account; nothing checks that the owner can handle it. Validate recipient addresses; for contract recipients, use explicit deposit instructions.

**Return values / external reads**: a program cannot return data to a client except via logs/return-data; clients read accounts or simulate. CPI return data exists but is narrow; prefer writing results into accounts the caller passed.

**Pull payments / withdrawals**: user-initiated `withdraw` with a signer check; funds in a PDA vault; sign the transfer with vault seeds.

**Time-based logic**: `Clock::get()` (or `Sysvar<Clock>`); store explicit deadlines in state.

**Factory contracts (`new Child()`/`CREATE2`)**: PDA creation per child via `init` with seeds; no deployment needed because child state is just an account owned by the same program.

**Upgrades and storage layout**: no proxies or storage-slot collisions. Layout changes are explicit account migrations (version byte, reserved bytes, migration instruction).

## Token and standard mappings

| Standard | On Solana | Notes |
|---|---|---|
| **ERC20** | Mint account + token accounts under the **Token Program** (or Token-2022). Create a token with one transaction, no program | `balanceOf` = token account `amount`; `transfer` = `TransferChecked`; `approve` = single delegate; `totalSupply` = mint `supply`; decimals on mint (amount in base units); minting/freezing via mint/freeze authority (can be a PDA); token accounts are usually the owner's **ATA** (create idempotently in the same transaction) |
| **ERC721** | A mint with supply 1/0 decimals + metadata (Metaplex Token Metadata), **Metaplex Core** (one account per NFT, plugins), compressed NFTs (Bubblegum), or Token-2022 with metadata extension | No token IDs: the mint address is the identity. Collection = a verified collection NFT; `ownerOf` needs an indexer (DAS) or largest-token-account lookup; programmable NFTs transfer through the Token Metadata program; no `safeTransferFrom` callback |
| **ERC1155** | One mint per token ID (all under the Token Program) | Fungible: decimals > 0; semi-fungible: 0 decimals, supply > 1; unique: supply 1. `safeBatchTransferFrom` = several `TransferChecked` instructions in one transaction (mind 1,232-byte limit; ALTs); `balanceOfBatch` = `getMultipleAccounts`; no operator approval; collection via metadata/token groups |
| **ERC2981 royalties** | Seller fee in Metaplex metadata; Core plugins; enforcement requires programmable/restricted transfer standards | Marketplace-dependent |
| **ERC4337** | Not needed: fee payer is any signer; batching/multisig native | Policy wallets = wallet program signing via PDA |
| **EIP-2612 permit** | Delegates, or the user signs the transaction itself with a third-party fee payer | Gasless UX comes from fee sponsorship |
| **ERC4626** | Vault program + share mint + vault token account + state PDA; see below | |
| **EIP-1967 proxy** | Upgrade authority | Freeze with `--final` |
| **ERC3643 / ERC5192 / ERC6551** | Token-2022 extensions (permanent delegate, transfer hooks, non-transferable) / program-owned PDA wallets | Read the matching page on solana.com |

When the original contract is "just a token with extra rules," first check whether Token-2022 extensions (transfer fee, non-transferable, transfer hook, permanent delegate, default account state, metadata pointer) already express the rules without a custom program.

## ERC4626 tokenized vaults

Shape on Solana: **underlying mint** (existing) · **share mint** (PDA, `mint::authority` = authority PDA) · **vault token account** (PDA, `token::authority` = authority PDA) · **vault state PDA** (bumps, totals if tracked) · **authority PDA** (separate; signs `mint_to`, `burn`, and outbound transfers). `deposit` = transfer underlying user -> vault, mint shares to user; `redeem` = burn shares, transfer underlying vault -> user. Every account is explicit, so wallets can preview exact deltas.

The solana.com ERC4626 example is **a sketch with real bugs**. Do not copy it. The correct design points:

1. **Compute shares from pre-deposit totals.** Read `total_assets` and share supply *before* the inbound transfer, explicitly. The sample transfers first and then reads `vault_token_account.amount`; in Anchor v1 that happens to return the stale pre-CPI copy (correct by accident, no `reload()`), but in v2 zero-copy token accounts read **live** bytes, so the same ordering divides by the post-transfer balance and under-mints shares. Never rely on staleness.
2. **Rounding favors the vault.** Deposit/mint: round shares **down**. Withdraw: round assets-out **down**, and for "withdraw exact assets" round shares-burned **up**. Use u128 intermediates and `checked_*`.
3. **Donation / first-depositor inflation.** A raw token-account balance as `total_assets` lets anyone "donate" tokens to skew the ratio. Use virtual shares/assets offsets (e.g. `(assets * (supply + 10^d)) / (total_assets + 1)`), a minimum first deposit with dead shares minted to a burn address, and/or internal accounting (`total_assets` tracked in state, updated only by your instructions).
4. **Zero-amount and zero-supply edge cases:** reject `shares == 0` outcomes on deposit (dust deposits that mint nothing) and `assets == 0` on redeem.
5. **Bind all accounts.** `vault_token_account` must be the PDA `["vault", mint]`; `share_mint` the PDA `["share_mint"]`; user token accounts constrained with `token::mint`/`token::authority`; `token_program` as `Program<Token>`. Use `transfer_checked`.
6. **Decimals.** Share mint decimals typically equal underlying decimals (+ offset if you use virtual shares); validate against the underlying mint at init.
7. **After CPI in v2:** the vault `Account<TokenAccount>` is zero-copy, so post-transfer balance reads are live with no `reload`/`revalidate_after_cpi` (the callee cannot resize or reassign a token account it does not own through your accounts struct). Still compute pre-state first.
8. **Receiver/owner generality:** ERC4626's `receiver`/`owner` split maps to separate "destination share account" and "authority" accounts; add delegate-based redeem only deliberately.
9. **Events:** `emit!` Deposit/Withdraw with caller, receiver, assets, shares; use `emit_cpi!` if indexers need guaranteed capture.
10. **Token-2022 underlying:** transfer fees mean received < sent; measure the vault balance delta, or reject mints with transfer-fee/hook extensions.

Sketch (v2 shape; verify compile):

```rust
pub fn deposit(ctx: &mut Context<Deposit>, assets: u64, decimals: u8) -> Result<()> {
    require!(assets > 0, VaultError::ZeroAmount);

    // 1. Pre-state, before moving funds
    let total_assets = ctx.accounts.vault_token.amount();
    let supply       = ctx.accounts.share_mint.supply();
    let shares: u64 = if supply == 0 {
        assets
    } else {
        // round down; virtual offset omitted here for brevity: add one for production
        ((assets as u128).checked_mul(supply as u128).ok_or(VaultError::Overflow)?
            / (total_assets as u128).max(1)) as u64
    };
    require!(shares > 0, VaultError::ZeroShares);

    // 2. Inbound transfer (user signs)
    ctx.accounts.token_program.transfer_checked(
        &mut ctx.accounts.user_token, &ctx.accounts.underlying_mint, &mut ctx.accounts.vault_token,
        &ctx.accounts.user, &[], assets, decimals,
    )?;

    // 3. Mint shares (authority PDA signs)
    let bump = [ctx.bumps.vault_authority];
    let seeds = [b"vault-authority".as_ref(), &bump];
    let signer_seeds = &[&seeds[..]];
    ctx.accounts.token_program.mint_to(
        &mut ctx.accounts.share_mint, &mut ctx.accounts.user_shares,
        &ctx.accounts.vault_authority, signer_seeds, shares,
    )?;
    emit!(DepositEvt { caller: *ctx.accounts.user.address(), assets, shares });
    Ok(())
}
```

## Worked example: voting

Solidity (mapping + constructor + loop validation) becomes:

- `Candidate` account per candidate: PDA seeds `[b"candidate", name_hash_or_name_bytes<=32]` storing `votes: PodU64`.
- `init_candidate` (admin-only): `init` the PDA; gate with `address = config.admin` + `Signer` (this is both `constructor` and `onlyOwner`).
- `vote_for_candidate`: take the candidate PDA via `seeds` + `bump = candidate.bump`, `checked_add` the votes.
- `validCandidate(...)` loop disappears: the instruction **fails if the candidate account does not exist or does not match the seeds**.
- `votesReceived` getter becomes a client fetch of the PDA.
- If votes must be one per voter, add a `["vote", candidate_or_election, voter]` PDA created by `init` (its existence prevents double voting).

## Mapping keys to seeds (worked example)

Solidity: `mapping(address => mapping(bytes32 => Review)) reviews;` plus a uniqueness check `require(!reviews[msg.sender][film].exists)`.
Solana: one account per `(reviewer, film, year)` with seeds `["review", reviewer, film_hash, year_le]`; `init` already fails if it exists, so the uniqueness check disappears. Include the owner in the seeds, hash >32-byte inputs client-side, and scope caller-chosen ids by owner. Full recipe and the v2 accounts struct: [design-patterns.md](design-patterns.md#pdas-as-a-keyvalue-store) and [Four canonical PDA roles](design-patterns.md#four-canonical-pda-roles).

## Off-chain and ecosystem changes

Rewriting the on-chain code is only part of a port.

- **Reading state.** EVM clients (viem/ethers) call contract functions. Solana clients (`@solana/kit`, Rust, Anchor-generated clients) derive addresses and fetch accounts; they must know which account holds each value, so publish your seeds and IDL.
- **Events.** There is no native event system: programs write logs (Anchor `emit!` encodes structured data into logs, which can be truncated). Anything that consumed `eth_getLogs` must be rebuilt on log parsing, webhooks, or gRPC streaming; use `emit_cpi!` for events an indexer must never miss.
- **Tests and CI.** Foundry/Hardhat -> Rust + LiteSVM (in-process, no validator) or Surfpool/`solana-test-validator` for integration. Differential test the original scenarios against the new program.
- **Tooling and review.** Solana's toolchain (Rust + Anchor) has a steeper curve and a smaller auditor pool than Solidity's; budget time for both. Proxy-pattern audit surface disappears (upgrades are native), but account-validation audit surface appears.
- **Fees and capacity.** Capacity planning shifts from "everyone shares one base fee" to "my own hot accounts set my users' fees" ([local fee markets](design-patterns.md#contention-and-scaling)).
- **Parallel EVM chains** (e.g. Monad, MegaETH) detect conflicts at runtime and keep Solidity bytecode; porting *to Solana* still means redesigning around declared accounts. Do not assume parallel-EVM experience transfers one to one.

### Port or not (decision aid)

A rewrite is costly: it replaces the on-chain code, the client layer, the tests and the indexing. Rough guide (framing from a vendor overview, so treat it as a starting point):

| Building | Leans toward |
|---|---|
| High-throughput consumer app (payments, trading, mints) where per-account fee isolation and parallelism pay off | Solana |
| DeFi that must compose with existing EVM liquidity, integrations, and auditors | Stay on EVM |
| Solidity-experienced team, latency-tolerant product | EVM or a parallel EVM chain |

If the decision is already made, the rest of this file is the playbook; if not, say so to the user instead of assuming a port is the right call.

## Things that have no equivalent

- Unbounded on-chain iteration/enumeration over "all users".
- Contract-initiated transactions (only signers submit); automation needs an off-chain keeper/crank.
- Callback hooks on token receipt (except Token-2022 transfer hooks, configured at mint level).
- Dynamic dispatch to an arbitrary address chosen at runtime without passing its accounts.
- `block.number`-style monotonic counters with stable semantics (use slot/timestamp deliberately).
- Implicit global state: everything must be an account the transaction names.

## Source-material cautions

- Code in this skill's porting examples is **Anchor v2**. If the project is on Anchor 1.x, write the v1 equivalent ([anchor-v1.md](anchor-v1.md)): `Context<T>` by value, `<'info>`, `Pubkey`, `Account<'info, T>` with `space = 8 + T::INIT_SPACE`, `CpiContext::new(program.key(), accounts)`, `token_interface::transfer_checked`, `has_one`, `ctx.bumps.x`.

- The solana.com guides show **Anchor v1 syntax** (`<'info>`, `Pubkey`, `ctx.bumps.get(..)`, `space = 8 + X::INIT_SPACE` on every account, `.to_account_info()` CPI). Translate to v2 using [anchor-v2.md](anchor-v2.md#v1-to-v2-pitfalls).
- Example code is illustrative, not audited. The ERC4626 sample has the ordering/inflation bugs above; the voting sample hard-codes an owner constant.
- Numbers like CU limits, tx size, CPI depth, rent rate change by SIMD; confirm live values.

## Further reading

- Alchemy, "EVM vs SVM: a developer's guide" (alchemy.com/overviews/evm-vs-svm): account models, parallel execution, local fee markets, what breaks in a port. Its Anchor sample uses v1 syntax (`Context<Increment>`, `<'info>`); translate per [anchor-v2.md](anchor-v2.md#v1-to-v2-pitfalls).
- Helius, "What are Solana PDAs?" (helius.dev/blog/solana-pda): PDAs as a key/value store, the four canonical roles.

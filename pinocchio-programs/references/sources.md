# Sources and how far to trust them (read December 2026)

Treat all of them as design references, not copy-paste. None targets 0.12.

| Source | Version | Good for | Watch out |
|---|---|---|---|
| docs.rs/pinocchio | latest | API authority (checked here against the 0.12.0 crate source) | - |
| helius.dev/blog/pinocchio | 2025 | why zero-copy is cheap | old API; says some crates are missing that now exist |
| quicknode vault guide | pre-0.10 | Shank + Codama flow | pre-funding the vault PDA blocks deposits |
| HongThaiPham/solana-pinocchio-examples | 0.8 | broad basics, token flows | old API |
| vict0rcarvalh0/pinocchio-guide | 0.10 | one example per System/Token CPI | thin wrappers without full validation; old token API |
| AvhiMaz/multisig @fcad9e8 | 0.11 | best structured example: tail layouts, safety comments, tests | unaudited |
| AvhiMaz/pinocchio-amm @2c907eb | 0.10 | AMM layout, bytemuck | vault authorities unchecked at init; u64 products; pre-funding blocks init |
| LimeChain/mona | 0.10 | low-CU router, `invoke_unchecked` | venue program IDs not compared; unaudited |
| RAYNBINGHAN3/solana-arbitrage-bot-cpi | 0.9 | multi-DEX adapters, profit check | overflow checks off |
| aarjn: blueshift_vault | 0.8 | minimal SOL vault | exact-empty requirement on deposit |
| aarjn: counterapp | 0.8 | layout helpers | update lacks owner check; names look inconsistent, unlikely to compile |
| aarjn: blueshift_escrow | - | - | instruction files are empty |

Findings come from reading the code, not from running those projects.

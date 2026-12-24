# Build, test, deploy

## Build
```sh
cargo build-sbf                      # target/deploy/<name>.so
solana address -k target/deploy/<name>-keypair.json   # put this in ID
```
Release profile: `lto = "fat"`, `codegen-units = 1`, `overflow-checks = true`.

The template was built with the platform-tools v1.59 cargo, target
`sbpf-solana-solana`, not with the `cargo build-sbf` wrapper.

## Test (LiteSVM)
Runs the real `.so` in-process: `add_program_from_file`, `set_account` to set up
mints and token accounts, `send_transaction`. See
`assets/template/tests/escrow.rs`.

```sh
cargo build-sbf && cargo test
PROGRAM_SO=path/to/program.so cargo test   # non-default location
```
The first test build is slow (several minutes). Rebuild the `.so` after every
program change: `cargo test` alone does not.

LiteSVM 0.18 pairs with `solana-address` 2, `solana-instruction` 3,
`solana-keypair`/`solana-signer` 3, `solana-message`/`solana-transaction` 4.
Its MSRV (1.97) is higher than the program's.

Cover: happy path, each failed check, pre-funded PDA, donated vault,
reinitialization, wrong signer. Assert the specific error, so a test cannot pass
for an unrelated reason. Print `compute_units_consumed`.

Mollusk is an alternative for single-instruction tests and CU benchmarks.

## Deploy
```sh
solana program deploy target/deploy/<name>.so \
  --program-id target/deploy/<name>-keypair.json --url devnet
```
Back up the program keypair and upgrade authority; never commit them.

## IDL and clients
Pinocchio generates neither. Options: Shank annotations to make an IDL, then
Codama to generate clients; or a small hand-written Rust client module behind a
`client` feature that builds `Instruction`s, shared with the tests.

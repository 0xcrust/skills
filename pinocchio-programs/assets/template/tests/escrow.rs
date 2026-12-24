//! Runs the compiled .so in LiteSVM. Build for SBF first, then `cargo test`.
//! Set PROGRAM_SO if the .so is not in target/deploy/.
use litesvm::LiteSVM;
use solana_account::Account;
use solana_address::{address, Address};
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;

const PROGRAM: Address = pinocchio_template::ID;
const TOKEN: Address = address!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const ATA: Address = address!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const SYSTEM: Address = address!("11111111111111111111111111111111");

fn pda(seeds: &[&[u8]], program: &Address) -> Address {
    Address::find_program_address(seeds, program).0
}
fn ata(wallet: &Address, mint: &Address) -> Address {
    pda(&[wallet.as_ref(), TOKEN.as_ref(), mint.as_ref()], &ATA)
}

fn put(svm: &mut LiteSVM, key: Address, owner: Address, data: Vec<u8>) {
    let lamports = svm.minimum_balance_for_rent_exemption(data.len());
    let account = Account { lamports, data, owner, executable: false, rent_epoch: 0 };
    svm.set_account(key, account).unwrap();
}
fn put_mint(svm: &mut LiteSVM, key: Address) {
    let mut d = vec![0u8; 82];
    d[36..44].copy_from_slice(&1_000_000u64.to_le_bytes());
    d[44] = 6; // decimals
    d[45] = 1; // initialized
    put(svm, key, TOKEN, d);
}
fn put_token(svm: &mut LiteSVM, key: Address, mint: &Address, owner: &Address, amount: u64) {
    let mut d = vec![0u8; 165];
    d[0..32].copy_from_slice(mint.as_ref());
    d[32..64].copy_from_slice(owner.as_ref());
    d[64..72].copy_from_slice(&amount.to_le_bytes());
    d[108] = 1; // initialized
    put(svm, key, TOKEN, d);
}
fn balance(svm: &LiteSVM, key: &Address) -> u64 {
    let a = svm.get_account(key).expect("token account");
    u64::from_le_bytes(a.data[64..72].try_into().unwrap())
}

/// Ok(compute units) or the debug form of the transaction error.
fn send(svm: &mut LiteSVM, signer: &Keypair, ix: Instruction) -> Result<u64, String> {
    svm.expire_blockhash();
    let msg = Message::new(&[ix], Some(&signer.pubkey()));
    let tx = Transaction::new(&[signer], msg, svm.latest_blockhash());
    svm.send_transaction(tx)
        .map(|m| m.compute_units_consumed)
        .map_err(|e| format!("{:?} {:?}", e.err, e.meta.logs))
}

struct Env {
    svm: LiteSVM,
    maker: Keypair,
    taker: Keypair,
    mint_a: Address,
    mint_b: Address,
    escrow: Address,
}

fn setup() -> Env {
    let mut svm = LiteSVM::new();
    let so = std::env::var("PROGRAM_SO")
        .unwrap_or_else(|_| "target/deploy/pinocchio_template.so".into());
    svm.add_program_from_file(PROGRAM, so).expect("build the .so first");
    let (maker, taker) = (Keypair::new(), Keypair::new());
    for k in [&maker, &taker] {
        svm.airdrop(&k.pubkey(), 1_000_000_000).unwrap();
    }
    let (mint_a, mint_b) = (Address::new_unique(), Address::new_unique());
    put_mint(&mut svm, mint_a);
    put_mint(&mut svm, mint_b);
    let (m, t) = (maker.pubkey(), taker.pubkey());
    put_token(&mut svm, ata(&m, &mint_a), &mint_a, &m, 100);
    put_token(&mut svm, ata(&t, &mint_b), &mint_b, &t, 50);
    put_token(&mut svm, ata(&t, &mint_a), &mint_a, &t, 0);
    let escrow = pda(&[b"escrow", m.as_ref(), &7u64.to_le_bytes()], &PROGRAM);
    Env { svm, maker, taker, mint_a, mint_b, escrow }
}

fn make_ix(e: &Env, receive: u64, amount: u64) -> Instruction {
    let m = e.maker.pubkey();
    let mut data = vec![0u8];
    for v in [7u64, receive, amount] {
        data.extend_from_slice(&v.to_le_bytes());
    }
    Instruction::new_with_bytes(PROGRAM, &data, vec![
        AccountMeta::new(m, true),
        AccountMeta::new(e.escrow, false),
        AccountMeta::new_readonly(e.mint_a, false),
        AccountMeta::new_readonly(e.mint_b, false),
        AccountMeta::new(ata(&m, &e.mint_a), false),
        AccountMeta::new(ata(&e.escrow, &e.mint_a), false),
        AccountMeta::new_readonly(SYSTEM, false),
        AccountMeta::new_readonly(TOKEN, false),
        AccountMeta::new_readonly(ATA, false),
    ])
}

fn take_ix(e: &Env, expected_receive: u64) -> Instruction {
    let (m, t) = (e.maker.pubkey(), e.taker.pubkey());
    let mut data = vec![1u8];
    data.extend_from_slice(&expected_receive.to_le_bytes());
    data.extend_from_slice(&100u64.to_le_bytes());
    Instruction::new_with_bytes(PROGRAM, &data, vec![
        AccountMeta::new(t, true),
        AccountMeta::new(m, false),
        AccountMeta::new(e.escrow, false),
        AccountMeta::new_readonly(e.mint_a, false),
        AccountMeta::new_readonly(e.mint_b, false),
        AccountMeta::new(ata(&e.escrow, &e.mint_a), false),
        AccountMeta::new(ata(&t, &e.mint_a), false),
        AccountMeta::new(ata(&t, &e.mint_b), false),
        AccountMeta::new(ata(&m, &e.mint_b), false),
        AccountMeta::new_readonly(SYSTEM, false),
        AccountMeta::new_readonly(TOKEN, false),
        AccountMeta::new_readonly(ATA, false),
    ])
}

fn refund_ix(e: &Env, who: Address) -> Instruction {
    Instruction::new_with_bytes(PROGRAM, &[2], vec![
        AccountMeta::new(who, true),
        AccountMeta::new(e.escrow, false),
        AccountMeta::new_readonly(e.mint_a, false),
        AccountMeta::new(ata(&e.escrow, &e.mint_a), false),
        AccountMeta::new(ata(&who, &e.mint_a), false),
        AccountMeta::new_readonly(TOKEN, false),
    ])
}

fn make(e: &mut Env) -> u64 {
    let ix = make_ix(e, 50, 100);
    send(&mut e.svm, &e.maker, ix).unwrap()
}

fn gone(svm: &LiteSVM, key: &Address) -> bool {
    svm.get_account(key).is_none_or(|a| a.lamports == 0)
}

#[test]
fn make_then_take() {
    let mut e = setup();
    let made = make(&mut e);
    let ix = take_ix(&e, 50);
    let took = send(&mut e.svm, &e.taker, ix).unwrap();
    println!("CU make={made} take={took}");
    let (m, t) = (e.maker.pubkey(), e.taker.pubkey());
    assert_eq!(balance(&e.svm, &ata(&t, &e.mint_a)), 100);
    assert_eq!(balance(&e.svm, &ata(&m, &e.mint_b)), 50);
    assert!(gone(&e.svm, &e.escrow));
    assert!(gone(&e.svm, &ata(&e.escrow, &e.mint_a)));
}

#[test]
fn prefunded_escrow_address_does_not_block_make() {
    let mut e = setup();
    e.svm.airdrop(&e.escrow, 1_000_000).unwrap();
    make(&mut e);
}

#[test]
fn donation_to_vault_does_not_block_refund() {
    let mut e = setup();
    make(&mut e);
    let vault = ata(&e.escrow, &e.mint_a);
    put_token(&mut e.svm, vault, &e.mint_a, &e.escrow, 101);
    let ix = refund_ix(&e, e.maker.pubkey());
    send(&mut e.svm, &e.maker, ix).unwrap();
    assert_eq!(balance(&e.svm, &ata(&e.maker.pubkey(), &e.mint_a)), 101);
    assert!(gone(&e.svm, &e.escrow));
}

#[test]
fn cannot_reinitialize() {
    let mut e = setup();
    make(&mut e);
    let m = e.maker.pubkey();
    put_token(&mut e.svm, ata(&m, &e.mint_a), &e.mint_a, &m, 100);
    let ix = make_ix(&e, 1, 1);
    let err = send(&mut e.svm, &e.maker, ix).unwrap_err();
    assert!(err.contains("already in use"), "{err}");
}

#[test]
fn changed_terms_are_rejected() {
    let mut e = setup();
    make(&mut e);
    let ix = take_ix(&e, 49);
    let err = send(&mut e.svm, &e.taker, ix).unwrap_err();
    assert!(err.contains("Custom(3)"), "{err}");
}

#[test]
fn forged_escrow_is_rejected() {
    let mut e = setup();
    make(&mut e);
    let mut account = e.svm.get_account(&e.escrow).unwrap();
    account.owner = Address::new_unique();
    e.svm.set_account(e.escrow, account).unwrap();
    let ix = take_ix(&e, 50);
    let err = send(&mut e.svm, &e.taker, ix).unwrap_err();
    assert!(err.contains("InvalidAccountOwner"), "{err}");
}

#[test]
fn payment_cannot_be_redirected() {
    let mut e = setup();
    make(&mut e);
    let t = e.taker.pubkey();
    let mine = Address::new_unique();
    put_token(&mut e.svm, mine, &e.mint_b, &t, 0);
    let mut ix = take_ix(&e, 50);
    ix.accounts[8] = AccountMeta::new(mine, false);
    let err = send(&mut e.svm, &e.taker, ix).unwrap_err();
    assert!(err.contains("InvalidArgument"), "{err}");
}

#[test]
fn only_maker_can_refund() {
    let mut e = setup();
    make(&mut e);
    let ix = refund_ix(&e, e.taker.pubkey());
    let err = send(&mut e.svm, &e.taker, ix).unwrap_err();
    assert!(err.contains("Custom(1)"), "{err}");
}

#[test]
fn sol_vault() {
    let mut e = setup();
    let (m, t) = (e.maker.pubkey(), e.taker.pubkey());
    let vault = pda(&[b"vault", m.as_ref()], &PROGRAM);
    let ix = |disc: u8, who: Address, amount: u64| {
        let mut data = vec![disc];
        data.extend_from_slice(&amount.to_le_bytes());
        Instruction::new_with_bytes(PROGRAM, &data, vec![
            AccountMeta::new(who, true),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(SYSTEM, false),
        ])
    };
    send(&mut e.svm, &e.maker, ix(3, m, 10_000_000)).unwrap();
    send(&mut e.svm, &e.taker, ix(4, t, 10_000_000)).unwrap_err();
    send(&mut e.svm, &e.maker, ix(4, m, 10_000_000)).unwrap();
    assert!(gone(&e.svm, &vault));
}

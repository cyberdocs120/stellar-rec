use soroban_sdk::{symbol_short, xdr::ToXdr, Address, Bytes, BytesN, Env, Map, Symbol, Vec};

use crate::types::RetirementReceipt;

const TTL_THRESHOLD: u32 = 17_280;
const TTL_BUMP: u32 = 518_400;

fn bump_instance(env: &Env) {
    env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_BUMP);
}

fn bump_persistent(env: &Env, key: &Bytes) {
    env.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_BUMP);
}

pub fn admin_key() -> Symbol {
    symbol_short!("Admin")
}

pub fn rec_token_key() -> Symbol {
    symbol_short!("RecT")
}

pub fn receipt_counter_key() -> Symbol {
    symbol_short!("RetCN")
}

pub fn retirement_fee_key() -> Symbol {
    symbol_short!("RetFee")
}

pub fn usdc_token_key() -> Symbol {
    symbol_short!("USDC")
}

pub fn fee_vault_key() -> Symbol {
    symbol_short!("FVal")
}

pub fn paused_key() -> Symbol {
    symbol_short!("Paus")
}

pub fn verifiers_key() -> Symbol {
    symbol_short!("Verif")
}

pub fn write_verifiers(env: &Env, verifiers: &Map<Address, bool>) {
    env.storage().instance().set(&verifiers_key(), verifiers);
    bump_instance(env);
}

pub fn read_verifiers(env: &Env) -> Map<Address, bool> {
    env.storage()
        .instance()
        .get(&verifiers_key())
        .unwrap_or(Map::new(env))
}

pub fn has_verifier(env: &Env, verifier: &Address) -> bool {
    let verifiers = read_verifiers(env);
    verifiers.contains_key(verifier.clone()) && verifiers.get(verifier.clone()).unwrap()
}

pub fn write_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&admin_key(), admin);
    bump_instance(env);
}

pub fn read_admin(env: &Env) -> Address {
    env.storage().instance().get(&admin_key()).unwrap()
}

pub fn write_rec_token(env: &Env, addr: &Address) {
    env.storage().instance().set(&rec_token_key(), addr);
    bump_instance(env);
}

pub fn read_rec_token(env: &Env) -> Address {
    env.storage().instance().get(&rec_token_key()).unwrap()
}

pub fn has_rec_token(env: &Env) -> bool {
    env.storage().instance().has(&rec_token_key())
}

pub fn write_receipt_counter(env: &Env, counter: u64) {
    env.storage()
        .instance()
        .set(&receipt_counter_key(), &counter);
    bump_instance(env);
}

pub fn read_receipt_counter(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&receipt_counter_key())
        .unwrap_or(0)
}

pub fn write_retirement_fee(env: &Env, fee: i128) {
    env.storage().instance().set(&retirement_fee_key(), &fee);
    bump_instance(env);
}

pub fn read_retirement_fee(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&retirement_fee_key())
        .unwrap_or(2_000_000i128)
}

pub fn write_usdc_token(env: &Env, addr: &Address) {
    env.storage().instance().set(&usdc_token_key(), addr);
    bump_instance(env);
}

pub fn read_usdc_token(env: &Env) -> Address {
    env.storage().instance().get(&usdc_token_key()).unwrap()
}

pub fn has_usdc_token(env: &Env) -> bool {
    env.storage().instance().has(&usdc_token_key())
}

pub fn write_fee_vault(env: &Env, addr: &Address) {
    env.storage().instance().set(&fee_vault_key(), addr);
    bump_instance(env);
}

pub fn read_fee_vault(env: &Env) -> Address {
    env.storage().instance().get(&fee_vault_key()).unwrap()
}

pub fn has_fee_vault(env: &Env) -> bool {
    env.storage().instance().has(&fee_vault_key())
}

pub fn write_paused(env: &Env, paused: bool) {
    env.storage().instance().set(&paused_key(), &paused);
    bump_instance(env);
}

pub fn read_paused(env: &Env) -> bool {
    env.storage().instance().get(&paused_key()).unwrap_or(false)
}

pub fn receipt_storage_key(env: &Env, receipt_id: &BytesN<32>) -> Bytes {
    let mut key = Bytes::new(env);
    key.push_back(0x01);
    for i in 0..32 {
        key.push_back(receipt_id.get(i).unwrap());
    }
    key
}

pub fn write_receipt(env: &Env, receipt_id: &BytesN<32>, receipt: &RetirementReceipt) {
    let key = receipt_storage_key(env, receipt_id);
    env.storage().persistent().set(&key, receipt);
    bump_persistent(env, &key);
}

pub fn read_receipt(env: &Env, receipt_id: &BytesN<32>) -> RetirementReceipt {
    let key = receipt_storage_key(env, receipt_id);
    env.storage().persistent().get(&key).unwrap()
}

pub fn has_receipt(env: &Env, receipt_id: &BytesN<32>) -> bool {
    let key = receipt_storage_key(env, receipt_id);
    env.storage().persistent().has(&key)
}

pub fn token_retirement_key(env: &Env, token_id: u64) -> Bytes {
    let mut key = Bytes::new(env);
    key.push_back(0x02);
    for b in token_id.to_be_bytes() {
        key.push_back(b);
    }
    key
}

pub fn write_retired_token(env: &Env, token_id: u64, receipt_id: &BytesN<32>) {
    let key = token_retirement_key(env, token_id);
    env.storage().persistent().set(&key, receipt_id);
    bump_persistent(env, &key);
}

pub fn read_retired_token(env: &Env, token_id: u64) -> Option<BytesN<32>> {
    let key = token_retirement_key(env, token_id);
    env.storage().persistent().get(&key)
}

pub fn has_retired_token(env: &Env, token_id: u64) -> bool {
    let key = token_retirement_key(env, token_id);
    env.storage().persistent().has(&key)
}

// ---------- Per-wallet receipt index ----------

fn wallet_receipts_key(env: &Env, wallet: &Address) -> Bytes {
    let mut key = Bytes::new(env);
    key.push_back(0x03);
    let wallet_bytes = wallet.to_xdr(env);
    for i in 0..wallet_bytes.len() {
        key.push_back(wallet_bytes.get(i).unwrap());
    }
    key
}

pub fn read_wallet_receipts(env: &Env, wallet: &Address) -> Vec<BytesN<32>> {
    let key = wallet_receipts_key(env, wallet);
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env))
}

pub fn add_wallet_receipt(env: &Env, wallet: &Address, receipt_id: &BytesN<32>) {
    let key = wallet_receipts_key(env, wallet);
    let mut receipts = read_wallet_receipts(env, wallet);
    receipts.push_back(receipt_id.clone());
    env.storage().persistent().set(&key, &receipts);
    bump_persistent(env, &key);
}

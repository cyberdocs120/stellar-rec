use soroban_sdk::{symbol_short, Address, Bytes, Env, Symbol, Vec};

use crate::types::{CfDPosition, Order, OrderSide};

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

pub fn fee_rate_key() -> Symbol {
    symbol_short!("FeeRt")
}

pub fn order_counter_key() -> Symbol {
    symbol_short!("OrCN")
}

pub fn rec_token_key() -> Symbol {
    symbol_short!("RecT")
}

pub fn usdc_token_key() -> Symbol {
    symbol_short!("USDC")
}

pub fn fee_vault_key() -> Symbol {
    symbol_short!("FVal")
}

pub fn oracle_handler_key() -> Symbol {
    symbol_short!("OraH")
}

pub fn paused_key() -> Symbol {
    symbol_short!("Paus")
}

pub fn write_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&admin_key(), admin);
    bump_instance(env);
}

pub fn read_admin(env: &Env) -> Address {
    env.storage().instance().get(&admin_key()).unwrap()
}

pub fn write_fee_rate(env: &Env, rate: u32) {
    env.storage().instance().set(&fee_rate_key(), &rate);
    bump_instance(env);
}

pub fn read_fee_rate(env: &Env) -> u32 {
    env.storage().instance().get(&fee_rate_key()).unwrap_or(10)
}

pub fn write_order_counter(env: &Env, counter: u64) {
    env.storage().instance().set(&order_counter_key(), &counter);
    bump_instance(env);
}

pub fn read_order_counter(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&order_counter_key())
        .unwrap_or(0)
}

pub fn write_rec_token(env: &Env, addr: &Address) {
    env.storage().instance().set(&rec_token_key(), addr);
    bump_instance(env);
}

pub fn read_rec_token(env: &Env) -> Address {
    env.storage().instance().get(&rec_token_key()).unwrap()
}

pub fn write_usdc_token(env: &Env, addr: &Address) {
    env.storage().instance().set(&usdc_token_key(), addr);
    bump_instance(env);
}

pub fn read_usdc_token(env: &Env) -> Address {
    env.storage().instance().get(&usdc_token_key()).unwrap()
}

pub fn write_fee_vault(env: &Env, addr: &Address) {
    env.storage().instance().set(&fee_vault_key(), addr);
    bump_instance(env);
}

pub fn read_fee_vault(env: &Env) -> Address {
    env.storage().instance().get(&fee_vault_key()).unwrap()
}

pub fn write_oracle_handler(env: &Env, addr: &Address) {
    env.storage().instance().set(&oracle_handler_key(), addr);
    bump_instance(env);
}

pub fn read_oracle_handler(env: &Env) -> Address {
    env.storage().instance().get(&oracle_handler_key()).unwrap()
}

pub fn write_paused(env: &Env, paused: bool) {
    env.storage().instance().set(&paused_key(), &paused);
    bump_instance(env);
}

pub fn read_paused(env: &Env) -> bool {
    env.storage().instance().get(&paused_key()).unwrap_or(false)
}

pub fn order_storage_key(env: &Env, order_id: u64) -> Bytes {
    let mut key = Bytes::new(env);
    key.push_back(0x10);
    for b in order_id.to_be_bytes() {
        key.push_back(b);
    }
    key
}

pub fn write_order(env: &Env, order_id: u64, order: &Order) {
    let key = order_storage_key(env, order_id);
    env.storage().persistent().set(&key, order);
    bump_persistent(env, &key);
}

pub fn read_order(env: &Env, order_id: u64) -> Order {
    let key = order_storage_key(env, order_id);
    env.storage().persistent().get(&key).unwrap()
}

pub fn has_order(env: &Env, order_id: u64) -> bool {
    let key = order_storage_key(env, order_id);
    env.storage().persistent().has(&key)
}

// ---------- Open Order Index (per side) ----------

fn open_orders_key(env: &Env, side: OrderSide) -> Bytes {
    let mut key = Bytes::new(env);
    key.push_back(0x11);
    key.push_back(match side {
        OrderSide::Buy => 0,
        OrderSide::Sell => 1,
    });
    key
}

pub fn read_open_orders(env: &Env, side: OrderSide) -> Vec<u64> {
    let key = open_orders_key(env, side);
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env))
}

fn write_open_orders(env: &Env, side: OrderSide, ids: &Vec<u64>) {
    let key = open_orders_key(env, side);
    env.storage().persistent().set(&key, ids);
    bump_persistent(env, &key);
}

pub fn add_open_order(env: &Env, side: OrderSide, order_id: u64) {
    let mut ids = read_open_orders(env, side);
    ids.push_back(order_id);
    write_open_orders(env, side, &ids);
}

pub fn remove_open_order(env: &Env, side: OrderSide, order_id: u64) {
    let mut ids = read_open_orders(env, side);
    for i in 0..ids.len() {
        if ids.get(i).unwrap() == order_id {
            ids.remove(i);
            write_open_orders(env, side, &ids);
            return;
        }
    }
}

// ---------- CfD Position Storage ----------

pub fn position_counter_key() -> Symbol {
    symbol_short!("PosCN")
}

pub fn write_position_counter(env: &Env, counter: u64) {
    env.storage()
        .instance()
        .set(&position_counter_key(), &counter);
    bump_instance(env);
}

pub fn read_position_counter(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&position_counter_key())
        .unwrap_or(0)
}

pub fn position_storage_key(env: &Env, position_id: u64) -> Bytes {
    let mut key = Bytes::new(env);
    key.push_back(0x20);
    for b in position_id.to_be_bytes() {
        key.push_back(b);
    }
    key
}

pub fn write_position(env: &Env, position_id: u64, position: &CfDPosition) {
    let key = position_storage_key(env, position_id);
    env.storage().persistent().set(&key, position);
    bump_persistent(env, &key);
}

pub fn read_position(env: &Env, position_id: u64) -> CfDPosition {
    let key = position_storage_key(env, position_id);
    env.storage().persistent().get(&key).unwrap()
}

pub fn has_position(env: &Env, position_id: u64) -> bool {
    let key = position_storage_key(env, position_id);
    env.storage().persistent().has(&key)
}

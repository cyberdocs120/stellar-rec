use soroban_sdk::{Env, Vec};

use crate::storage::*;
use crate::types::*;

fn is_better_order(candidate: &Order, current: &Order, descending: bool) -> bool {
    if descending {
        candidate.price > current.price
            || (candidate.price == current.price && candidate.timestamp < current.timestamp)
    } else {
        candidate.price < current.price
            || (candidate.price == current.price && candidate.timestamp < current.timestamp)
    }
}

fn open_orders_by_side(env: &Env, side: OrderSide) -> Vec<Order> {
    let ids = read_open_orders(env, side);
    let mut orders: Vec<Order> = Vec::new(env);

    for i in 0..ids.len() {
        let id = ids.get(i).unwrap();
        if has_order(env, id) {
            let order = read_order(env, id);
            if order.side == side && order.status == OrderStatus::Open && order.remaining_qty > 0 {
                orders.push_back(order);
            }
        }
    }

    orders
}

fn sorted_orders(env: &Env, side: OrderSide, descending: bool) -> Vec<Order> {
    let mut orders = open_orders_by_side(env, side);
    if orders.len() <= 1 {
        return orders;
    }

    let mut sorted: Vec<Order> = Vec::new(env);
    while !orders.is_empty() {
        let mut best_idx = 0u32;
        let mut best = orders.get(0).unwrap();
        for i in 1..orders.len() {
            let cur = orders.get(i).unwrap();
            if is_better_order(&cur, &best, descending) {
                best = cur;
                best_idx = i;
            }
        }
        orders.remove(best_idx);
        sorted.push_back(best);
    }
    sorted
}

fn best_order(env: &Env, side: OrderSide, descending: bool) -> Option<Order> {
    let ids = read_open_orders(env, side);
    let mut best: Option<Order> = None;

    for i in 0..ids.len() {
        let id = ids.get(i).unwrap();
        if has_order(env, id) {
            let order = read_order(env, id);
            if order.side == side && order.status == OrderStatus::Open && order.remaining_qty > 0 {
                best = match best {
                    None => Some(order),
                    Some(cur) if is_better_order(&order, &cur, descending) => Some(order),
                    Some(cur) => Some(cur),
                };
            }
        }
    }

    best
}

pub fn buy_orders(env: &Env) -> Vec<Order> {
    sorted_orders(env, OrderSide::Buy, true)
}

pub fn sell_orders(env: &Env) -> Vec<Order> {
    sorted_orders(env, OrderSide::Sell, false)
}

pub fn best_bid(env: &Env) -> Option<Order> {
    best_order(env, OrderSide::Buy, true)
}

pub fn best_ask(env: &Env) -> Option<Order> {
    best_order(env, OrderSide::Sell, false)
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.12.2
use std::any::type_name_of_val;
use std::mem::{size_of, size_of_val};

fn main() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // an adapter chain: plain structs and direct calls
    let chain_total: i32 = transactions
        .iter()
        .map(|(_, amount)| *amount)
        .filter(|amount| *amount < 0)
        .sum();
    println!("chain total: {chain_total}");

    // the loop the optimizer turns the chain into
    let mut loop_total = 0;
    for (_, amount) in &transactions {
        if *amount < 0 {
            loop_total += amount;
        }
    }
    println!("loop total: {loop_total}");

    // Takeaway 1: the same answer
    assert_eq!(chain_total, loop_total);
    // Takeaway 2: the chain is one concrete type, Filter around Map
    let chain = transactions
        .iter()
        .map(|(_, amount)| *amount)
        .filter(|amount| *amount < 0);
    let name = type_name_of_val(&chain);
    assert!(name.starts_with("core::iter::adapters::filter::Filter<"));
    assert!(name.contains("core::iter::adapters::map::Map<"));
    // Takeaway 2: no bigger than the slice iterator inside it
    assert_eq!(size_of_val(&chain), size_of::<std::slice::Iter<'_, (u8, i32)>>());
    // Takeaway 2: a closure that captures nothing takes no bytes
    let is_payment = |amount: &i32| *amount < 0;
    assert_eq!(size_of_val(&is_payment), 0);
    assert_eq!(chain.sum::<i32>(), chain_total);
    // Watch out: a capturing closure carries what it captures
    let limit = 0;
    let capturing = transactions
        .iter()
        .map(|(_, amount)| *amount)
        .filter(|amount| *amount < limit);
    let plain = transactions.iter().map(|(_, amount)| *amount).filter(|amount| *amount < 0);
    assert!(size_of_val(&capturing) > size_of_val(&plain));
    assert_eq!(capturing.sum::<i32>(), chain_total);
    // Watch out: a boxed iterator is a different type, called through the box
    let boxed: Box<dyn Iterator<Item = i32>> = Box::new(plain);
    assert!(type_name_of_val(&boxed).contains("dyn core::iter::traits::iterator::Iterator"));
    assert_eq!(boxed.sum::<i32>(), chain_total);
    // Watch out: cargo run makes a debug build
    assert!(cfg!(debug_assertions));
    // Takeaway 3: fold carries a running balance in the same style
    let closing = transactions.iter().fold(500, |balance, (_, amount)| balance + amount);
    assert_eq!(closing, 670);
}

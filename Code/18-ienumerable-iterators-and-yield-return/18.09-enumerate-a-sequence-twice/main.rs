// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.9.2
use std::cell::Cell;

fn main() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // run the chain once and keep the result
    let payments: Vec<i32> = transactions
        .iter()
        .map(|(_, amount)| *amount)
        .filter(|amount| *amount < 0)
        .collect();
    let count = payments.len();
    let total: i32 = payments.iter().sum();
    println!("payments: {count}");
    println!("total paid: {total}");

    // Takeaway 2: collect ran the filter once per transaction
    let mut calls = 0;
    let counted: Vec<i32> = transactions
        .iter()
        .map(|(_, amount)| *amount)
        .filter(|amount| {
            calls += 1;
            *amount < 0
        })
        .collect();
    assert_eq!(calls, 6);
    assert_eq!(counted, payments);
    // Watch out: reading the Vec does not use it up
    assert_eq!(payments.iter().max(), Some(&-15));
    assert_eq!(payments.len(), 4);
    // Watch out: clone() copies the iterator and runs the chain again
    let clone_calls = Cell::new(0);
    let chain = transactions
        .iter()
        .map(|(_, amount)| *amount)
        .filter(|amount| {
            clone_calls.set(clone_calls.get() + 1);
            *amount < 0
        });
    let cloned_count = chain.clone().count();
    let cloned_total: i32 = chain.sum();
    assert_eq!((cloned_count, cloned_total), (4, -150));
    assert_eq!(clone_calls.get(), 12);
    // Watch out: a closure that builds the chain gives a fresh iterator
    let fresh = || transactions.iter().filter(|(_, amount)| *amount < 0);
    assert_eq!(fresh().count(), 4);
    assert_eq!(fresh().map(|(_, amount)| *amount).sum::<i32>(), -150);
    // Watch out: by_ref lends the iterator, so the rest is still there
    let mut rest = transactions
        .iter()
        .map(|(_, amount)| *amount)
        .filter(|amount| *amount < 0);
    let first_two: i32 = rest.by_ref().take(2).sum();
    let the_others: i32 = rest.sum();
    assert_eq!((first_two, the_others), (-75, -75));

    one_pass_for_both_answers();
}

// Code 18.9.4
fn one_pass_for_both_answers() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // carry the count and the total through one pass
    let (count, total) = transactions
        .iter()
        .filter(|(_, amount)| *amount < 0)
        .fold((0, 0), |(count, total), (_, amount)| {
            (count + 1, total + amount)
        });
    println!("payments: {count}");
    println!("total paid: {total}");

    // Takeaway 3: fold ran the filter once per transaction
    let mut calls = 0;
    let folded = transactions
        .iter()
        .filter(|(_, amount)| {
            calls += 1;
            *amount < 0
        })
        .fold((0, 0), |(count, total), (_, amount)| (count + 1, total + amount));
    assert_eq!(folded, (4, -150));
    assert_eq!(calls, 6);
}

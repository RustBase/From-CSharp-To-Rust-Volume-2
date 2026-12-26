// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.1.2
fn main() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    let mut checks = 0;

    // an iterator: it describes the work and holds no payments yet
    let payments = transactions
        .iter()
        .filter(|transaction| {
            checks += 1;
            transaction.1 < 0
        })
        .map(|transaction| transaction.1);
    println!("payments defined");

    let first_two: Vec<i32> = payments.take(2).collect();
    println!("first two payments: {first_two:?}");
    println!("transactions checked: {checks}");

    // Takeaway 2: take(2) stopped the filter at the third transaction
    assert_eq!(checks, 3);

    keep_the_answers();
}

// Code 18.1.4
fn keep_the_answers() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    let mut checks = 0;

    // collect runs the chain to the end, once
    let payment_list: Vec<i32> = transactions
        .iter()
        .filter(|transaction| {
            checks += 1;
            transaction.1 < 0
        })
        .map(|transaction| transaction.1)
        .collect();
    println!("all payments: {payment_list:?}");
    println!("transactions checked: {checks}");

    // a Vec answers from memory
    let total: i32 = payment_list.iter().sum();
    println!("{} payments, total {total}", payment_list.len());
    println!("transactions checked: {checks}");

    // Takeaway 3: reading the Vec twice runs no closure
    let again: i32 = payment_list.iter().sum();
    assert_eq!(again, total);
    assert_eq!(checks, 6);
    // Watch out: a fresh chain over the same array starts from the first item
    let fresh: Vec<i32> = transactions
        .iter()
        .filter(|transaction| transaction.1 < 0)
        .map(|transaction| transaction.1)
        .collect();
    assert_eq!(fresh, payment_list);
    // Watch out: by_ref takes two and leaves the rest in the same iterator
    let mut amounts = transactions.iter().map(|transaction| transaction.1);
    let opening: Vec<i32> = amounts.by_ref().take(2).collect();
    let rest: Vec<i32> = amounts.collect();
    assert_eq!(opening, [120, -45]);
    assert_eq!(rest, [-30, 200, -15, -60]);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.8.2
use std::collections::BTreeSet;

fn main() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // one pass fills both lists
    let (days, amounts): (Vec<u8>, Vec<i32>) =
        transactions.iter().copied().unzip();
    println!("days: {days:?}");
    println!("amounts: {amounts:?}");

    // Takeaway 1: unzip reads each pair once
    let mut reads = 0;
    let (counted_days, _): (Vec<u8>, Vec<i32>) = transactions
        .iter()
        .inspect(|_| reads += 1)
        .copied()
        .unzip();
    assert_eq!(reads, 6);
    assert_eq!(counted_days, days);
    // Takeaway 1: the loop with two pushes builds the same lists
    let mut loop_days = Vec::new();
    let mut loop_amounts = Vec::new();
    for &(day, amount) in &transactions {
        loop_days.push(day);
        loop_amounts.push(amount);
    }
    assert_eq!((loop_days, loop_amounts), (days.clone(), amounts.clone()));
    // Takeaway 2: zip puts the pairs back together
    let again: Vec<(u8, i32)> = days.into_iter().zip(amounts).collect();
    assert_eq!(again, transactions);
    // Watch out: into_iter on a Vec yields owned pairs, no copied needed
    let owned = transactions.to_vec();
    let (owned_days, _): (Vec<u8>, Vec<i32>) = owned.into_iter().unzip();
    assert_eq!(owned_days, [1, 1, 2, 4, 4, 5]);
    // Watch out: partition splits by a condition, not into halves
    let (paid, received): (Vec<(u8, i32)>, Vec<(u8, i32)>) =
        transactions.iter().partition(|(_, amount)| *amount < 0);
    assert_eq!((paid.len(), received.len()), (4, 2));

    a_different_collection_on_each_side();
}

// Code 18.8.4
fn a_different_collection_on_each_side() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // a sorted set on the left, a list on the right
    let (payment_days, payments): (BTreeSet<u8>, Vec<i32>) = transactions
        .iter()
        .copied()
        .filter(|(_, amount)| *amount < 0)
        .unzip();
    println!("payment days: {payment_days:?}");
    println!("payments: {payments:?}");

    // Takeaway 3: the set dropped the repeated day and kept the order
    assert_eq!(payment_days.len(), 4);
    assert_eq!(payments.len(), 4);
    assert_eq!(payment_days.into_iter().collect::<Vec<u8>>(), [1, 2, 4, 5]);
    // Takeaway 3: a String can be one side too
    let (letters, _): (String, Vec<i32>) =
        [('a', 1), ('b', 2)].into_iter().unzip();
    assert_eq!(letters, "ab");
}

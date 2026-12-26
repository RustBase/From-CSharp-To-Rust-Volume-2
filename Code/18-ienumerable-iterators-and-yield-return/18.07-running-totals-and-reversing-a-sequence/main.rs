// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.7.2
fn main() {
    let opening = 500;
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // scan keeps the running total inside the iterator
    let balances: Vec<i32> = transactions
        .iter()
        .scan(opening, |balance, transaction| {
            *balance += transaction.1;
            Some(*balance)
        })
        .collect();
    println!("balances: {balances:?}");
    println!("lowest balance: {}", balances.iter().min().unwrap());
    println!("closing balance: {}", balances[balances.len() - 1]);

    // Watch out: returning None from scan ends the sequence
    let until_low: Vec<i32> = transactions
        .iter()
        .scan(opening, |balance, transaction| {
            *balance += transaction.1;
            if *balance < 550 { None } else { Some(*balance) }
        })
        .collect();
    assert_eq!(until_low, [620, 575]);
    // Watch out: fold gives only the closing balance
    let closing = transactions
        .iter()
        .fold(opening, |balance, transaction| balance + transaction.1);
    assert_eq!(closing, 670);
    // Watch out: a second scan starts again from its own opening
    let again: Vec<i32> = transactions
        .iter()
        .scan(opening, |balance, transaction| {
            *balance += transaction.1;
            Some(*balance)
        })
        .collect();
    assert_eq!(again, balances);

    walk_from_the_back();
    reverse_what_only_goes_forward();
}

// Code 18.7.4
fn walk_from_the_back() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    println!("newest first:");
    for (index, (day, amount)) in transactions.iter().enumerate().rev() {
        println!("    transaction {index}: day {day}, {amount}");
    }
    let last_three: Vec<i32> = transactions
        .iter()
        .rev()
        .take(3)
        .map(|transaction| transaction.1)
        .collect();
    println!("last three: {last_three:?}");

    // Takeaway 3: rev reads from the back, one item for the newest
    let mut reads = 0;
    let newest = transactions.iter().inspect(|_| reads += 1).rev().next();
    assert_eq!(newest, Some(&(5, -60)));
    assert_eq!(reads, 1);
    let mut looked_at = 0;
    let _three: Vec<i32> = transactions
        .iter()
        .inspect(|_| looked_at += 1)
        .rev()
        .take(3)
        .map(|transaction| transaction.1)
        .collect();
    assert_eq!(looked_at, 3);
    // Watch out: rev before enumerate counts from the back instead
    let after: Vec<usize> = transactions
        .iter()
        .rev()
        .enumerate()
        .map(|(index, _)| index)
        .take(2)
        .collect();
    assert_eq!(after, [0, 1]);
    // Watch out: reverse() changes the array itself, rev() leaves it alone
    let mut in_place = transactions;
    in_place.reverse();
    assert_eq!(in_place[0], (5, -60));
    assert_eq!(transactions[0], (1, 120));
}

// Code 18.7.6
fn reverse_what_only_goes_forward() {
    let opening = 500;
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // scan only goes forward, so collect first, then reverse the Vec
    let mut balances: Vec<i32> = transactions
        .iter()
        .scan(opening, |balance, transaction| {
            *balance += transaction.1;
            Some(*balance)
        })
        .collect();
    balances.reverse();
    println!("balances, newest first: {balances:?}");

    // Takeaway 5: iter().rev() over the collected Vec gives the same order
    let mut forward = balances.clone();
    forward.reverse();
    let backward: Vec<i32> = forward.iter().rev().copied().collect();
    assert_eq!(backward, balances);
}

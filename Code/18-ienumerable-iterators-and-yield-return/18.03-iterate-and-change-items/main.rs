// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.3.2
fn main() {
    let opening = 500;
    let mut transactions: Vec<(u8, i32)> =
        vec![(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // iter_mut hands out each tuple as a &mut
    for transaction in transactions.iter_mut() {
        if transaction.1 < 0 {
            transaction.1 -= 1;
        }
    }
    println!("with fees: {transactions:?}");
    let total: i32 = transactions.iter().map(|transaction| transaction.1).sum();
    println!("closing balance: {}", opening + total);

    let original: Vec<(u8, i32)> =
        vec![(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    // Takeaway 2: the days were left alone
    for (changed, before) in transactions.iter().zip(&original) {
        assert_eq!(changed.0, before.0);
    }
    // Watch out: a destructured &mut field needs the dereference operator
    let mut with_star = original.clone();
    for (_, amount) in with_star.iter_mut() {
        if *amount < 0 {
            *amount -= 1;
        }
    }
    assert_eq!(with_star, transactions);
    // Watch out: for over &mut v is the same loop, for_each the same walk
    let mut with_ref_mut = original.clone();
    for transaction in &mut with_ref_mut {
        if transaction.1 < 0 {
            transaction.1 -= 1;
        }
    }
    assert_eq!(with_ref_mut, transactions);
    let mut with_for_each = original.clone();
    with_for_each
        .iter_mut()
        .filter(|transaction| transaction.1 < 0)
        .for_each(|transaction| transaction.1 -= 1);
    assert_eq!(with_for_each, transactions);
    // Watch out: new lines are collected first and added after the loop
    let mut with_fee_lines = original.clone();
    let mut fee_lines = Vec::new();
    for transaction in with_fee_lines.iter_mut() {
        if transaction.1 < 0 {
            fee_lines.push((transaction.0, -1));
        }
    }
    with_fee_lines.extend(fee_lines);
    assert_eq!(with_fee_lines.len(), 10);
}

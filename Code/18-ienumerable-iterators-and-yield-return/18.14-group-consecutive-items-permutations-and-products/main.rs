// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.14.2
use itertools::{Itertools, iproduct};

fn main() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // a new group starts each time the day changes
    let by_day = transactions.iter().chunk_by(|(day, _)| *day);
    for (day, group) in &by_day {
        let total: i32 = group.map(|(_, amount)| amount).sum();
        println!("    day {day}: {total}");
    }

    // Takeaway 1: the daily totals of the C# loop
    let totals: Vec<(u8, i32)> = transactions
        .iter()
        .chunk_by(|(day, _)| *day)
        .into_iter()
        .map(|(day, group)| (day, group.map(|(_, amount)| amount).sum()))
        .collect();
    assert_eq!(totals, [(1, 75), (2, -30), (4, 185), (5, -60)]);
    // Watch out: the standard library's chunk_by on a slice, no crate
    let busy_days: Vec<u8> = transactions
        .chunk_by(|left, right| left.0 == right.0)
        .filter(|chunk| chunk.len() > 1)
        .map(|chunk| chunk[0].0)
        .collect();
    assert_eq!(busy_days, [1, 4]);
    let slice_totals: Vec<(u8, i32)> = transactions
        .chunk_by(|left, right| left.0 == right.0)
        .map(|chunk| (chunk[0].0, chunk.iter().map(|(_, amount)| amount).sum()))
        .collect();
    assert_eq!(slice_totals, totals);
    // Watch out: only neighbors are grouped
    let with_correction: [(u8, i32); 4] = [(1, 120), (1, -45), (2, -30), (1, 10)];
    let groups: Vec<u8> = with_correction
        .iter()
        .chunk_by(|(day, _)| *day)
        .into_iter()
        .map(|(day, _)| day)
        .collect();
    assert_eq!(groups, [1, 2, 1]);
    // Watch out: chunks cuts by size, like Chunk
    assert_eq!(transactions.chunks(4).count(), 2);

    every_pair();
    every_order();
    every_day_with_every_account();
}

// Code 18.14.4
fn every_pair() {
    let payments = [-45, -30, -15, -60];

    // every pair j < k, each pair once
    for (index, pair) in payments.iter().combinations(2).enumerate() {
        if pair[0] + pair[1] == -75 {
            println!("    pair {index}: {}, {}", pair[0], pair[1]);
        }
    }

    // Takeaway 3: six pairs from four payments
    assert_eq!(payments.iter().combinations(2).count(), 6);
    // Watch out: array_combinations gives fixed-size arrays
    let as_arrays: Vec<[i32; 2]> = payments
        .iter()
        .copied()
        .array_combinations()
        .filter(|[first, second]| first + second == -75)
        .collect();
    assert_eq!(as_arrays, [[-45, -30], [-15, -60]]);
    // Watch out: items are told apart by position, not by value
    let repeated = [-15, -15, -60];
    let pairs: Vec<Vec<i32>> = repeated.iter().copied().combinations(2).collect();
    assert_eq!(pairs, [vec![-15, -15], vec![-15, -60], vec![-15, -60]]);
    assert_eq!(repeated.iter().copied().combinations(2).unique().count(), 2);
}

// Code 18.14.6
fn every_order() {
    let standing_orders = ["rent", "phone", "gym"];
    for (index, order) in standing_orders.iter().permutations(3).enumerate() {
        println!("    order {index}: {}", order.iter().join(", "));
    }

    // Watch out: the counts grow fast
    assert_eq!(standing_orders.iter().permutations(3).count(), 6);
    let six = [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    assert_eq!(six.iter().permutations(6).count(), 720);
    assert_eq!((1..=12u64).product::<u64>(), 479_001_600);
}

// Code 18.14.8
fn every_day_with_every_account() {
    let days: [u8; 2] = [1, 15];
    let accounts = ["current", "savings"];

    // for each day, every account
    for (day, account) in days.iter().cartesian_product(accounts.iter()) {
        println!("    day {day}: {account}");
    }

    // Takeaway 5: iproduct! gives the same pairs
    let by_macro: Vec<(u8, &str)> = iproduct!(days, accounts).collect();
    let by_method: Vec<(u8, &str)> =
        days.into_iter().cartesian_product(accounts).collect();
    assert_eq!(by_macro, by_method);
    assert_eq!(by_macro.len(), 4);
}

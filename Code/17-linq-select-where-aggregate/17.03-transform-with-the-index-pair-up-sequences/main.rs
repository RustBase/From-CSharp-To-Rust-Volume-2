// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.3.2
fn main() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // enumerate passes the index first
    let numbered: Vec<String> = orders
        .iter()
        .enumerate()
        .map(|(index, order)| {
            format!("{}. {}: {} x{}", index + 1, order.0, order.1, order.2)
        })
        .collect();
    println!("packing slip:");
    for line in &numbered {
        println!("    {line}");
    }

    // Takeaway 4: zipping the endless range 1.. numbers the lines from 1
    let counted: Vec<String> = (1..)
        .zip(orders.iter())
        .map(|(num, order)| {
            format!("{}. {}: {} x{}", num, order.0, order.1, order.2)
        })
        .collect();
    assert_eq!(counted, numbered);
    // Watch out: the index is a usize; convert it to multiply with a u32
    let weighted: u32 = orders
        .iter()
        .enumerate()
        .map(|(index, order)| index as u32 * order.2)
        .sum();
    assert_eq!(weighted, 0 * 2 + 1 * 1 + 2 * 1 + 3 * 3 + 4 * 0);
    // Watch out: 1..6 stops at 5, the Range(1, 5) of C#
    assert_eq!((1..6).collect::<Vec<u32>>(), [1, 2, 3, 4, 5]);
    assert_eq!((1..5).last(), Some(4));

    pair_up();
}

// Code 17.3.4
fn pair_up() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    let discounts: [u32; 3] = [10, 0, 5];

    // zip pairs the items and stops at the shorter sequence
    let discounted: Vec<String> = orders
        .iter()
        .zip(discounts.iter())
        .map(|(order, discount)| {
            let price = order.3 * (100 - discount) / 100;
            format!("{}: {} -> {price}", order.1, order.3)
        })
        .collect();
    println!("discounted prices:");
    for (index, line) in discounted.iter().enumerate() {
        println!("    discount {index}: {line}");
    }

    // Takeaway 3 and Watch out: five orders and three discounts give three pairs
    assert_eq!(discounted.len(), 3);
    // Takeaway 3: zip on its own gives the pairs as tuples
    let pairs: Vec<(&str, u32)> =
        orders.iter().map(|order| order.1).zip(discounts).collect();
    assert_eq!(pairs, [("tea", 10), ("coffee", 0), ("mug", 5)]);
    // the free function std::iter::zip does the same
    assert_eq!(std::iter::zip(orders.iter(), discounts.iter()).count(), 3);
}

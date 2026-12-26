// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.14.2
use std::cmp::Reverse;
use std::collections::BTreeMap;

fn main() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // from, let and where
    let mut big_lines: Vec<_> = orders
        .iter()
        .map(|order| (order.2 * order.3, order))
        .filter(|(total, _)| *total >= 900)
        .collect();
    // orderby total descending
    big_lines.sort_by_key(|(total, _)| Reverse(*total));
    // select
    println!("lines of 900 cents or more:");
    for (index, (total, order)) in big_lines.iter().enumerate() {
        println!("    line {index}: {} {} {total}", order.0, order.1);
    }

    // Takeaway 2: a for loop builds the same list
    let mut by_loop = Vec::new();
    for order in &orders {
        let total = order.2 * order.3;
        if total >= 900 {
            by_loop.push((total, order));
        }
    }
    by_loop.sort_by_key(|(total, _)| Reverse(*total));
    assert_eq!(by_loop, big_lines);

    in_memory_query();
    asked_twice();
}

// Code 17.14.4
fn in_memory_query() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    let min_quantity = 1;

    let mut spent: BTreeMap<&str, u32> = BTreeMap::new();
    for order in orders.iter().filter(|order| order.2 >= min_quantity) {
        *spent.entry(order.0).or_insert(0) += order.2 * order.3;
    }
    println!("spent per customer:");
    for (customer, total) in &spent {
        println!("    {customer} spent {total}");
    }

    // Takeaway 3: Mary's filter line was left out by the filter
    assert_eq!(spent.len(), 3);
    assert_eq!(spent["Mary"], 1200);
}

// Code 17.14.6
fn asked_twice() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let paid_query = || orders.iter().filter(|order| order.2 > 0);
    println!("paid lines: {}", paid_query().count());
    let units: u32 = paid_query().map(|order| order.2).sum();
    println!("paid units: {units}");

    // Takeaway 4: collect once, or clone the iterator before a consumer
    let paid: Vec<_> = orders.iter().filter(|order| order.2 > 0).collect();
    assert_eq!(paid.len(), 4);
    let free = orders.iter().filter(|order| order.2 == 0);
    assert_eq!(free.clone().count(), 1);
    assert_eq!(free.map(|order| order.1).collect::<Vec<_>>(), ["filter"]);
    // Takeaway 4: one walk calls the closure once per line
    let mut calls = 0;
    let counted = orders
        .iter()
        .filter(|order| {
            calls += 1;
            order.2 > 0
        })
        .count();
    assert_eq!((counted, calls), (4, 5));
    // Watch out: min on no items gives None
    let no_prices: Vec<u32> = Vec::new();
    assert_eq!(no_prices.iter().min(), None);
    assert_eq!(no_prices.iter().find(|price| **price > 0), None);
    assert_eq!(no_prices.iter().copied().reduce(|left, right| left + right), None);
}

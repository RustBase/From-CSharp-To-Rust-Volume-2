// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.1.2
fn main() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // one line total per order, in the same order
    let line_totals: Vec<u32> =
        orders.iter().map(|order| order.2 * order.3).collect();
    println!("line totals: {line_totals:?}");

    // one field of each order
    let products: Vec<&str> = orders.iter().map(|order| order.1).collect();
    println!("products: {}", products.join(", "));

    // Takeaway 1: iter() only borrows, so the orders are all still there
    assert_eq!(orders.len(), 5);
    assert_eq!(orders[0], ("John Smith", "tea", 2, 450));
    // Takeaway 1: one result per item, in the same order
    assert_eq!(line_totals, [900, 1200, 800, 1350, 0]);
    // Takeaway 2: the turbofish and Vec<_> build the same list
    let by_turbofish =
        orders.iter().map(|order| order.2 * order.3).collect::<Vec<u32>>();
    assert_eq!(by_turbofish, line_totals);
    let inferred: Vec<_> = orders.iter().map(|order| order.2 * order.3).collect();
    assert_eq!(inferred, line_totals);

    other_targets();
}

// Code 17.1.4
use std::collections::VecDeque;

fn other_targets() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // the turbofish puts the type on the call, so join can follow
    let customers = orders.iter().map(|order| order.0).collect::<Vec<_>>();
    println!("customers: {}", customers.join(", "));

    let initials: String = orders
        .iter()
        .map(|order| order.1.chars().next().unwrap_or('?'))
        .collect();
    println!("initials: {initials}");

    let mut queue: VecDeque<u32> =
        orders.iter().map(|order| order.2 * order.3).collect();
    if let Some(first) = queue.pop_front() {
        println!("queue: first out {first}, {} left", queue.len());
    }

    // Takeaway 3: &str pieces collect into a String too, as string.Concat does
    let joined: String = orders.iter().map(|order| order.0).collect();
    assert_eq!(joined, "John SmithMaryJohn SmithSamMary");
    // Takeaway 4: pop_front on an empty queue is None, not an exception
    let mut empty: VecDeque<u32> = VecDeque::new();
    assert_eq!(empty.pop_front(), None);
    // Watch out: every collect builds a new collection; the queue owns its values
    assert_eq!(queue.len(), 4);
    assert_eq!(orders.len(), 5);
}

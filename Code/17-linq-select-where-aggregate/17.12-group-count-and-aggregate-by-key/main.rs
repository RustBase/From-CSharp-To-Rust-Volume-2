// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.12.2
use std::collections::{BTreeMap, HashMap};

fn main() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let mut bought: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for order in &orders {
        bought.entry(order.0).or_default().push(order.1);
    }
    println!("purchases per customer:");
    for (customer, products) in &bought {
        println!("    {customer} bought {}", products.join(", "));
    }

    // Takeaway 2: each group keeps the line order
    assert_eq!(bought["John Smith"], ["tea", "mug"]);
    // Takeaway 4: fold with the same entry line builds the same map
    let by_fold: BTreeMap<&str, Vec<&str>> =
        orders.iter().fold(BTreeMap::new(), |mut groups, order| {
            groups.entry(order.0).or_default().push(order.1);
            groups
        });
    assert_eq!(by_fold, bought);
    // Watch out: chunk_by groups neighbors only, five runs for three customers
    let runs = orders.chunk_by(|left, right| left.0 == right.0).count();
    assert_eq!(runs, 5);
    // Watch out: a HashMap holds the same groups, in an order of its own
    let mut unordered: HashMap<&str, Vec<&str>> = HashMap::new();
    for order in &orders {
        unordered.entry(order.0).or_default().push(order.1);
    }
    let mut keys: Vec<&str> = unordered.keys().copied().collect();
    keys.sort();
    assert_eq!(keys, ["John Smith", "Mary", "Sam"]);

    count_and_sum();
}

// Code 17.12.4
fn count_and_sum() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let mut lines_per_product: BTreeMap<&str, u32> = BTreeMap::new();
    let mut spent: BTreeMap<&str, u32> = BTreeMap::new();
    for order in &orders {
        *lines_per_product.entry(order.1).or_insert(0) += 1;
        *spent.entry(order.0).or_insert(0) += order.2 * order.3;
    }
    println!("lines per product:");
    for (product, count) in &lines_per_product {
        println!("    lines of {product}: {count}");
    }
    println!("spent per customer:");
    for (customer, total) in &spent {
        println!("    {customer} spent {total}");
    }

    // Takeaway 3: the BTreeMap walks its keys sorted
    let products: Vec<&str> = lines_per_product.keys().copied().collect();
    assert_eq!(products, ["coffee", "filter", "mug", "tea"]);
    assert_eq!(spent["Mary"], 1200);
}

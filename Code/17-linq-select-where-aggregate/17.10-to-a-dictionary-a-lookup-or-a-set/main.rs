// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.10.2
use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let prices: HashMap<&str, u32> =
        orders.iter().map(|order| (order.1, order.3)).collect();
    println!("products priced: {}", prices.len());
    println!("price of tea: {}", prices["tea"]);

    let customers: HashSet<&str> = orders.iter().map(|order| order.0).collect();
    println!("customers: {}", customers.len());
    let listed = if customers.contains("Mary") { "yes" } else { "no" };
    println!("Mary is a customer: {listed}");

    // Takeaway 2: the same line into a BTreeMap gives sorted keys
    let sorted: BTreeMap<&str, u32> =
        orders.iter().map(|order| (order.1, order.3)).collect();
    let keys: Vec<&str> = sorted.keys().copied().collect();
    assert_eq!(keys, ["coffee", "filter", "mug", "tea"]);
    // Watch out: a repeated key keeps the last value without a word
    let last_product: HashMap<&str, &str> =
        orders.iter().map(|order| (order.0, order.1)).collect();
    assert_eq!(last_product.len(), 3);
    assert_eq!(last_product["John Smith"], "mug");
    // Watch out: get returns None for a missing key, where [] panics
    assert_eq!(prices.get("spoon"), None);

    lookup();
}

// Code 17.10.4
fn lookup() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let bought: HashMap<&str, Vec<&str>> =
        orders.iter().fold(HashMap::new(), |mut lists, order| {
            lists.entry(order.0).or_default().push(order.1);
            lists
        });
    println!("purchases:");
    for name in ["John Smith", "Mary", "Sam", "Kim"] {
        match bought.get(name) {
            Some(products) => {
                println!("    {name} bought: {}", products.join(", "));
            }
            None => println!("    {name} bought: nothing"),
        }
    }

    // Takeaway 3: products kept in line order; Kim has no entry
    assert_eq!(bought["John Smith"], ["tea", "mug"]);
    assert!(!bought.contains_key("Kim"));
    // Takeaway 3: the for loop with the same entry line builds the same map
    let mut by_loop: HashMap<&str, Vec<&str>> = HashMap::new();
    for order in &orders {
        by_loop.entry(order.0).or_default().push(order.1);
    }
    assert_eq!(by_loop, bought);
}

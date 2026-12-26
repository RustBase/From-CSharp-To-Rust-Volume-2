// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.13.2
use std::collections::{BTreeSet, HashMap, HashSet};

fn main() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let mut seen = HashSet::new();
    let products: Vec<&str> = orders.iter()
        .map(|order| order.1)
        .filter(|product| seen.insert(*product))
        .collect();
    println!("products: {}", products.join(", "));
    let mut seen_customers = HashSet::new();
    let first_lines: Vec<String> = orders.iter()
        .filter(|order| seen_customers.insert(order.0))
        .map(|order| format!("{} {}", order.0, order.1))
        .collect();
    println!("first line per customer: {}", first_lines.join(", "));

    // Watch out: dedup drops only neighbors, so all five products stay
    let mut neighbors: Vec<&str> = orders.iter().map(|order| order.1).collect();
    neighbors.dedup();
    assert_eq!(neighbors.len(), 5);
    // Watch out: sort first and dedup gives the four products, sorted
    neighbors.sort();
    neighbors.dedup();
    assert_eq!(neighbors, ["coffee", "filter", "mug", "tea"]);

    set_operations();
    join();
    group_join();
}

// Code 17.13.4
fn set_operations() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let tea_buyers: BTreeSet<&str> = orders.iter()
        .filter(|order| order.1 == "tea")
        .map(|order| order.0)
        .collect();
    let spenders: BTreeSet<&str> = orders.iter()
        .filter(|order| order.3 > 500)
        .map(|order| order.0)
        .collect();
    let either: Vec<_> = tea_buyers.union(&spenders).copied().collect();
    let both: Vec<_> = tea_buyers.intersection(&spenders).copied().collect();
    let tea_only: Vec<_> = tea_buyers.difference(&spenders).copied().collect();
    println!("tea or over 500: {}", either.join(", "));
    println!("tea and over 500: {}", both.join(", "));
    println!("tea only: {}", tea_only.join(", "));

    // Takeaway 3: the operators build the same three sets
    let either_set: BTreeSet<&str> = either.iter().copied().collect();
    assert_eq!(&tea_buyers | &spenders, either_set);
    assert_eq!((&tea_buyers & &spenders).len(), both.len());
    assert_eq!((&tea_buyers - &spenders).len(), tea_only.len());
}

// Code 17.13.6
fn join() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    let customers =
        [("John Smith", "Lisbon"), ("Mary", "Oslo"), ("Kim", "Rome")];

    let city_of: HashMap<&str, &str> = customers.iter().copied().collect();
    let shipped: Vec<String> = orders
        .iter()
        .filter_map(|order| {
            let city = city_of.get(order.0)?;
            Some(format!("{} {} ships to {city}", order.0, order.1))
        })
        .collect();
    println!("shipping list:");
    for (index, line) in shipped.iter().enumerate() {
        println!("    line {index}: {line}");
    }

    // Takeaway 4 and Watch out: four lines, Sam's dropped
    assert_eq!(shipped.len(), 4);
    assert!(shipped.iter().all(|line| !line.starts_with("Sam")));
    // Takeaway 5: a left join keeps Sam's line with a stand-in
    let left: Vec<String> = orders
        .iter()
        .map(|order| {
            let city = city_of.get(order.0).copied().unwrap_or("unknown");
            format!("{} {} ships to {city}", order.0, order.1)
        })
        .collect();
    assert_eq!(left.len(), 5);
    assert_eq!(left[3], "Sam tea ships to unknown");
    // Watch out: a repeated key in the table keeps the last value
    let twice = [("John Smith", "Lisbon"), ("John Smith", "Porto")];
    let city_twice: HashMap<&str, &str> = twice.iter().copied().collect();
    assert_eq!(city_twice.len(), 1);
    assert_eq!(city_twice["John Smith"], "Porto");
}

// Code 17.13.8
fn group_join() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    let customers =
        [("John Smith", "Lisbon"), ("Mary", "Oslo"), ("Kim", "Rome")];

    let mut lines_of: HashMap<&str, Vec<&str>> = HashMap::new();
    for order in &orders {
        lines_of.entry(order.0).or_default().push(order.1);
    }
    println!("orders per customer:");
    for (name, city) in &customers {
        match lines_of.get(name) {
            Some(products) => {
                println!("    {name} in {city}: {}", products.join(", "));
            }
            None => println!("    {name} in {city}: no orders"),
        }
    }

    // Takeaway 5: Kim has no entry; a nested filter gives the same groups
    assert!(!lines_of.contains_key("Kim"));
    for (name, _) in &customers {
        let nested: Vec<&str> = orders
            .iter()
            .filter(|order| order.0 == *name)
            .map(|order| order.1)
            .collect();
        assert_eq!(nested, lines_of.get(name).cloned().unwrap_or_default());
    }
}

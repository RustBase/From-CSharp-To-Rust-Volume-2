// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.7.2
fn main() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // with a seed: the accumulator starts at 0
    let basket_total = orders
        .iter()
        .fold(0, |total, order| total + order.2 * order.3);
    println!("basket total: {basket_total}");

    // without a seed: the first item starts the accumulator
    let longest = orders
        .iter()
        .map(|order| order.1)
        .reduce(|kept, next| if next.len() > kept.len() { next } else { kept });
    if let Some(name) = longest {
        println!("longest product name: {name}");
    }

    // Takeaway 1: sum gives the same total
    assert_eq!(
        basket_total,
        orders.iter().map(|order| order.2 * order.3).sum::<u32>()
    );
    // Watch out: on no orders, reduce is None and fold is its seed
    let no_orders: Vec<(&str, &str, u32, u32)> = Vec::new();
    assert_eq!(no_orders.iter().map(|order| order.1).reduce(|kept, _| kept), None);
    assert_eq!(no_orders.iter().fold(0, |total, order| total + order.2 * order.3), 0);
    // Watch out: the seed sets the type; convert each item to it
    let big_total = orders
        .iter()
        .fold(0_u64, |total, order| total + u64::from(order.2 * order.3));
    assert_eq!(big_total, 4250);
    // Watch out: max_by_key keeps the last of equal maximums
    let by_key = orders.iter().map(|order| order.1).max_by_key(|name| name.len());
    assert_eq!(by_key, Some("filter"));
    assert_eq!(longest, Some("coffee"));

    fold_into_a_string();
}

// Code 17.7.4
fn fold_into_a_string() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // a seed of another type: the product names as one line
    let product_list = orders.iter().fold(String::new(), |mut list, order| {
        if !list.is_empty() {
            list.push_str(", ");
        }
        list.push_str(order.1);
        list
    });
    println!("products: {product_list}");

    // Takeaway 4: collect and join give the same line
    let joined = orders.iter().map(|order| order.1).collect::<Vec<_>>().join(", ");
    assert_eq!(product_list, joined);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.8.2
fn main() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let any_free = orders.iter().any(|order| order.2 == 0);
    let all_paid = orders.iter().all(|order| order.2 > 0);
    println!("any free line: {}", if any_free { "yes" } else { "no" });
    println!("all lines paid: {}", if all_paid { "yes" } else { "no" });

    let products: Vec<&str> = orders.iter().map(|order| order.1).collect();
    let mug_sold = products.contains(&"mug");
    println!("mug sold: {}", if mug_sold { "yes" } else { "no" });

    // Takeaway 1: Mary's filter line decides both answers
    assert!(any_free && !all_paid);
    // Takeaway 2: the same question asked of the iterator, with no list
    assert!(orders.iter().any(|order| order.1 == "mug"));
    // Watch out: on no items, any is false and all is true
    let no_orders: Vec<(&str, &str, u32, u32)> = Vec::new();
    assert!(!no_orders.iter().any(|order| order.2 == 0));
    assert!(no_orders.iter().all(|order| order.2 > 0));
    // Watch out: a list of Strings is searched with iter().any
    let owned: Vec<String> = products.iter().map(|name| name.to_string()).collect();
    assert!(owned.iter().any(|name| name == "mug"));
    assert!(owned.contains(&String::from("mug")));

    find_first();
    stop_early();
}

// Code 17.8.4
fn find_first() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let coffee = orders.iter().find(|order| order.1 == "coffee");
    if let Some((customer, _, quantity, price)) = coffee {
        println!("first coffee: {customer}, {quantity} x {price}");
    }
    match orders.iter().find(|order| order.1 == "spoon") {
        Some(order) => println!("spoon order: {}", order.0),
        None => println!("spoon order: none"),
    }

    // Takeaway 3: find gives a reference into the list, or None
    assert_eq!(coffee, Some(&orders[1]));
    assert_eq!(orders.iter().find(|order| order.1 == "spoon"), None);
    // Takeaway 3: position is FindIndex
    assert_eq!(orders.iter().position(|order| order.1 == "coffee"), Some(1));
    // Watch out: find stops at the first match; it looked at two lines
    let mut looked_at = 0;
    let found = orders.iter().find(|order| {
        looked_at += 1;
        order.1 == "coffee"
    });
    assert!(found.is_some());
    assert_eq!(looked_at, 2);
}

// Code 17.8.6
fn stop_early() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let until_free: Vec<&str> = orders
        .iter()
        .take_while(|order| order.2 > 0)
        .map(|order| order.1)
        .collect();
    println!("before the first free line: {}", until_free.join(", "));
    let from_sam: Vec<&str> = orders
        .iter()
        .skip_while(|order| order.0 != "Sam")
        .map(|order| order.1)
        .collect();
    println!("from Sam on: {}", from_sam.join(", "));

    // Takeaway 4
    assert_eq!(until_free, ["tea", "coffee", "mug", "tea"]);
    assert_eq!(from_sam, ["tea", "filter"]);
    // Watch out: take_while stops at the first failure; filter keeps going
    let cheap_run = orders.iter().take_while(|order| order.3 < 1000).count();
    let cheap_all = orders.iter().filter(|order| order.3 < 1000).count();
    assert_eq!(cheap_run, 1);
    assert_eq!(cheap_all, 4);
}

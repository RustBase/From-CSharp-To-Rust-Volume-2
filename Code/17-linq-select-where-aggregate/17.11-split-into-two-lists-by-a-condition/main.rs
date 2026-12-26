// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.11.2
fn main() {
    // customer, product, quantity, unit price in cents
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let (paid, free): (Vec<&(&str, &str, u32, u32)>, Vec<_>) =
        orders.iter().partition(|order| order.2 > 0);
    let paid_products: Vec<&str> = paid.iter().map(|order| order.1).collect();
    let free_products: Vec<&str> = free.iter().map(|order| order.1).collect();
    println!("paid lines: {}", paid_products.join(", "));
    println!("free lines: {}", free_products.join(", "));
    let revenue: u32 = paid.iter().map(|order| order.2 * order.3).sum();
    println!("paid revenue: {revenue}");

    // Takeaway 2: the lists hold references into orders, in their order
    assert!(std::ptr::eq(paid[0], &orders[0]));
    assert!(std::ptr::eq(free[0], &orders[4]));
    // Takeaway 3: two filter calls build the same lists in two passes
    let paid_again: Vec<_> = orders.iter().filter(|order| order.2 > 0).collect();
    let free_again: Vec<_> =
        orders.iter().filter(|order| order.2 == 0).collect();
    assert_eq!(paid, paid_again);
    assert_eq!(free, free_again);
    // Watch out: partition asks once per item
    let mut asked = 0;
    let (_, _): (Vec<&(&str, &str, u32, u32)>, Vec<_>) =
        orders.iter().partition(|order| {
            asked += 1;
            order.2 > 0
        });
    assert_eq!(asked, 5);
    // Watch out: one side may be empty, and is still a list
    let (cheap, dear): (Vec<&(&str, &str, u32, u32)>, Vec<_>) =
        orders.iter().partition(|order| order.3 < 5000);
    assert_eq!((cheap.len(), dear.len()), (5, 0));
    // Watch out: cloned() gives lists that own their tuples
    let (owned_paid, _): (Vec<(&str, &str, u32, u32)>, Vec<_>) =
        orders.iter().cloned().partition(|order| order.2 > 0);
    assert_eq!(owned_paid.len(), 4);

    split_texts();
}

// Code 17.11.4
fn split_texts() {
    let typed = ["2", "x", "3", ""];

    let (valid, rejected): (Vec<&str>, Vec<&str>) =
        typed.iter().partition(|text| text.parse::<u32>().is_ok());
    println!("valid texts: {}", valid.join(", "));
    println!("rejected texts: {}", rejected.len());

    // Takeaway 4: the rejected texts keep their order
    assert_eq!(rejected, ["x", ""]);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.2.2
fn main() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // keep the orders with a quantity above zero
    let paid: Vec<_> = orders.iter().filter(|order| order.2 > 0).collect();
    println!("paid lines: {}", paid.len());

    // filter, then map
    let tea_buyers: Vec<&str> = orders
        .iter()
        .filter(|order| order.1 == "tea")
        .map(|order| order.0)
        .collect();
    println!("tea buyers: {}", tea_buyers.join(", "));

    // Takeaway 1: the order is kept, and the items are references into orders
    let first: &(&str, &str, u32, u32) = paid[0];
    assert!(std::ptr::eq(first, &orders[0]));
    assert_eq!(paid[3].0, "Sam");
    // Takeaway 2: map runs only on the items that pass the filter
    let mut mapped = 0;
    let _buyers: Vec<&str> = orders
        .iter()
        .filter(|order| order.1 == "tea")
        .map(|order| {
            mapped += 1;
            order.0
        })
        .collect();
    assert_eq!(mapped, 2);
    // Watch out: cloned() before collect gives owned copies of the matches
    let copies: Vec<(&str, &str, u32, u32)> =
        orders.iter().filter(|order| order.2 > 0).cloned().collect();
    assert_eq!(copies.len(), 4);

    plain_numbers();
    drop_failures();
}

// Code 17.2.4
fn plain_numbers() {
    let line_totals: Vec<u32> = vec![900, 1200, 800, 1350, 0];

    // the pattern &&total takes both references off
    let big: Vec<u32> =
        line_totals.iter().filter(|&&total| total >= 1000).copied().collect();
    println!("big lines: {big:?}");

    // Takeaway 3: the three ways to reach the number agree
    let by_deref: Vec<u32> =
        line_totals.iter().filter(|total| **total >= 1000).copied().collect();
    let copied_first: Vec<u32> =
        line_totals.iter().copied().filter(|total| *total >= 1000).collect();
    assert_eq!(by_deref, big);
    assert_eq!(copied_first, big);
}

// Code 17.2.6
fn drop_failures() {
    let quantity_texts = ["2", "x", "3", ""];

    // parse gives Some(number) or None, filter_map keeps the numbers
    let quantities: Vec<u32> = quantity_texts
        .iter()
        .filter_map(|text| text.parse::<u32>().ok())
        .collect();
    println!("quantities: {quantities:?}");

    // keep the gaps, then flatten drops the Nones before the sum
    let parsed: Vec<Option<u32>> =
        quantity_texts.iter().map(|text| text.parse::<u32>().ok()).collect();
    let total: u32 = parsed.iter().flatten().sum();
    println!("total units: {total}");

    // Takeaway 5: flatten gives the same numbers as filter_map
    let known: Vec<u32> = parsed.iter().flatten().copied().collect();
    assert_eq!(known, quantities);
    assert_eq!(parsed, [Some(2), None, Some(3), None]);
    // Watch out: the type on the let flows back into parse
    let inferred: Vec<u32> =
        quantity_texts.iter().filter_map(|text| text.parse().ok()).collect();
    assert_eq!(inferred, quantities);
    // Watch out: two texts were dropped without a word
    assert_eq!(quantity_texts.len() - quantities.len(), 2);
    // Watch out: parse does not trim
    assert!(" 3".parse::<u32>().is_err());
    assert_eq!(" 3".trim().parse::<u32>(), Ok(3));
    // Watch out: a sum of the Options is None when any is None
    assert_eq!(parsed.iter().copied().sum::<Option<u32>>(), None);
}

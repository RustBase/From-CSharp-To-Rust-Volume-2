// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.4.2
use std::iter;

fn main() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // one entry per unit: a sequence per order, run together
    let units: Vec<&str> = orders
        .iter()
        .flat_map(|order| iter::repeat_n(order.1, order.2 as usize))
        .collect();
    println!("units ({}): {}", units.len(), units.join(", "));

    // every word of every description
    let descriptions = ["green tea", "dark roast coffee", "big mug"];
    let words: Vec<&str> =
        descriptions.iter().flat_map(|text| text.split(' ')).collect();
    println!("words: {}", words.join(", "));

    // Takeaway 1 and Watch out: the filter with quantity 0 adds nothing
    assert!(!units.contains(&"filter"));
    // Takeaway 3: flat_map(transform) is map(transform) followed by flatten
    let words_again: Vec<&str> =
        descriptions.iter().map(|text| text.split(' ')).flatten().collect();
    assert_eq!(words_again, words);
    // Watch out: chars() gives the characters of every description
    let letters = descriptions.iter().flat_map(|text| text.chars()).count();
    assert_eq!(letters, 33);

    cross_join();
}

// Code 17.4.4
fn cross_join() {
    let products = ["tea", "coffee", "mug"];
    let sizes = ["S", "L"];

    // a map inside a flat_map: every product in every size
    let variants: Vec<String> = products
        .iter()
        .flat_map(|product| {
            sizes.iter().map(move |size| format!("{product}-{size}"))
        })
        .collect();
    println!("variants: {}", variants.join(", "));

    // every pair of customers once: a filter after the cross join
    let customers = ["John Smith", "Mary", "Sam"];
    let pairs: Vec<String> = customers
        .iter()
        .flat_map(|first| customers.iter().map(move |second| (first, second)))
        .filter(|(first, second)| first < second)
        .map(|(first, second)| format!("{first} & {second}"))
        .collect();
    println!("pairs: {}", pairs.join(", "));

    // Takeaway 5: two nested for loops build the same variants
    let mut by_loop = Vec::new();
    for product in &products {
        for size in &sizes {
            by_loop.push(format!("{product}-{size}"));
        }
    }
    assert_eq!(by_loop, variants);
    // Watch out: < on text compares by character code, so "Z" < "a"
    assert!("Z" < "a");
    // Watch out: the cross join builds every pair before the filter
    let all_pairs = customers
        .iter()
        .flat_map(|first| customers.iter().map(move |second| (first, second)))
        .count();
    assert_eq!(all_pairs, 9);
}

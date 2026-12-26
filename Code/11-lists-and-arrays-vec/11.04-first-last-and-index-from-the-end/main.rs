// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.4.2
fn main() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let sam: Vec<u32> = Vec::new();

    if let Some(first) = steps.first() {
        println!("first day: {first}");
    }
    if let Some(last) = steps.last() {
        println!("last day: {last}");
    }
    match sam.first() {
        Some(first) => println!("Sam's first day: {first}"),
        None => println!("Sam's first day: none yet"),
    }
    let first_or_zero = sam.first().copied().unwrap_or(0);
    println!("Sam's first day or zero: {first_or_zero}");

    // Takeaway 1: first and last give a reference to the item
    assert_eq!(steps.first(), Some(&4200));
    assert_eq!(steps.last(), Some(&9800));
    // Watch out: a list holding 0 and an empty list give different answers
    let rest_day: Vec<u32> = vec![0];
    assert_eq!(rest_day.first(), Some(&0));
    assert_eq!(sam.first(), None);
    // Watch out: compare with Some(&4200), or copy the number out first
    assert!(steps.first() == Some(&4200));
    assert!(steps.first().copied() == Some(4200));
    // Watch out: steps[0] on an empty list panics
    std::panic::set_hook(Box::new(|_| {}));
    let empty_index = std::panic::catch_unwind(|| sam[0]);
    let _ = std::panic::take_hook();
    assert!(empty_index.is_err());

    from_the_end();
}

// Code 11.4.4
fn from_the_end() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let mary: Vec<u32> = vec![5000];

    println!("last day: {}", steps[steps.len() - 1]);
    println!("day before last: {}", steps[steps.len() - 2]);
    match mary.len().checked_sub(2) {
        Some(index) => println!("Mary's day before last: {}", mary[index]),
        None => println!("Mary's day before last: none"),
    }

    // Takeaway 4: checked_sub finds the index on a list long enough
    assert_eq!(steps.len().checked_sub(2), Some(5));
    // Takeaway 5: checked_sub and get together answer None for any n too large
    let mut found: Option<&u32> = None;
    if let Some(index) = steps.len().checked_sub(7) {
        found = steps.get(index);
    }
    assert_eq!(found, Some(&4200));
    assert_eq!(steps.len().checked_sub(8), None);
    // Watch out: len() - 2 on a one-day list panics in a debug build
    std::panic::set_hook(Box::new(|_| {}));
    let too_short = std::panic::catch_unwind(|| mary[mary.len() - 2]);
    let _ = std::panic::take_hook();
    assert!(too_short.is_err());
}

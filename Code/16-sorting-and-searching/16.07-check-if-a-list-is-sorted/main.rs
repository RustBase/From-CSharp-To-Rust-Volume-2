// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.7.2
fn main() {
    let mut times: Vec<u16> = vec![3012, 2655, 3012, 2710, 2899];

    let sorted = times.is_sorted();
    println!("sorted as registered: {}", if sorted { "yes" } else { "no" });
    times.sort();
    println!("times: {times:?}");
    let sorted = times.is_sorted();
    println!("after sorting: {}", if sorted { "yes" } else { "no" });

    // Takeaway 1 and Watch out: the two 3012s count as sorted
    assert!(times.is_sorted());
    assert_eq!(times, [2655, 2710, 2899, 3012, 3012]);
    // Watch out: is_sorted_by wants a bool; is_le turns an Ordering into one
    assert!(times.is_sorted_by(|left, right| left.cmp(right).is_le()));
    // Watch out: a NaN makes is_sorted false
    let paces = [4.43, f64::NAN, 4.52];
    assert!(!paces.is_sorted());
    assert!([4.43, 4.52, 5.02].is_sorted());
    // Watch out: an empty list and a one-element list are sorted
    let none: Vec<u16> = Vec::new();
    assert!(none.is_sorted());
    assert!([2655].is_sorted());
    // Watch out: binary_search does not check, and misses 2899 here
    let race_order: [u16; 5] = [3012, 2655, 3012, 2710, 2899];
    assert!(race_order.binary_search(&2899).is_err());

    by_key_or_rule();
}

// Code 16.7.4
fn by_key_or_rule() {
    let mut results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    let by_time = results.is_sorted_by_key(|runner| runner.1);
    println!("results by time: {}", if by_time { "yes" } else { "no" });
    results.sort_by_key(|runner| runner.1);
    let by_time = results.is_sorted_by_key(|runner| runner.1);
    println!("after sorting by time: {}", if by_time { "yes" } else { "no" });
    // the closure answers "are these two neighbors in order?"
    let strictly = results.is_sorted_by(|left, right| left.1 < right.1);
    println!("strictly increasing: {}", if strictly { "yes" } else { "no" });

    // Takeaway 3: the stable sort kept John Smith before Sam
    assert_eq!(results[3].0, "John Smith");
    assert_eq!(results[4].0, "Sam");
    // Takeaway 4: a slowest-first list passes with >=
    let mut slowest_first = results.clone();
    slowest_first.reverse();
    assert!(slowest_first.is_sorted_by(|left, right| left.1 >= right.1));
    assert!(!slowest_first.is_sorted_by_key(|runner| runner.1));
}

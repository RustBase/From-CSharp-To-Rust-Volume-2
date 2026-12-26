// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.1.2
fn main() {
    let mut times: Vec<u32> = vec![3012, 2655, 3012, 2710, 2899];

    // a new sorted list is a copy that we sort
    let mut fastest_first = times.clone();
    fastest_first.sort();
    println!("fastest first: {fastest_first:?}");
    println!("desk order: {times:?}");
    // sort the list itself
    times.sort();
    println!("sorted in place: {times:?}");

    // Takeaway 2: sort returns (), not the list
    let mut again: Vec<u32> = vec![2899, 2655];
    let result = again.sort();
    assert_eq!(result, ());
    assert_eq!(again, [2655, 2899]);
    // Takeaway 3: an array sorts the same way, in place
    let mut week: [u32; 3] = [3012, 2655, 2710];
    week.sort();
    assert_eq!(week, [2655, 2710, 3012]);
    assert_eq!(fastest_first, times);

    sort_descending();
}

// Code 16.1.4
use std::cmp::Reverse;

fn sort_descending() {
    let times: Vec<u32> = vec![3012, 2655, 3012, 2710, 2899];

    // the key is wrapped in Reverse, so larger times come first
    let mut slowest_first = times.clone();
    slowest_first.sort_by_key(|&time| Reverse(time));
    println!("slowest first: {slowest_first:?}");
    // the comparison with its two sides swapped
    let mut by_compare = times.clone();
    by_compare.sort_by(|left, right| right.cmp(left));
    println!("swapped compare: {by_compare:?}");

    // Takeaway 5: sort then reverse gives the same list for plain numbers
    let mut by_reverse = times.clone();
    by_reverse.sort();
    by_reverse.reverse();
    assert_eq!(by_reverse, slowest_first);
    // Watch out: with ties, sort then reverse is not a descending sort
    let results: Vec<(&str, u32)> = vec![
        ("John Smith", 3012), ("Mary", 2655), ("Sam", 3012),
        ("Kim", 2710), ("Alex", 2899),
    ];
    let mut descending = results.clone();
    descending.sort_by_key(|runner| Reverse(runner.1));
    assert_eq!(descending[0].0, "John Smith");
    assert_eq!(descending[1].0, "Sam");
    let mut reversed = results.clone();
    reversed.sort_by_key(|runner| runner.1);
    reversed.reverse();
    assert_eq!(reversed[0].0, "Sam");
    assert_eq!(reversed[1].0, "John Smith");
}

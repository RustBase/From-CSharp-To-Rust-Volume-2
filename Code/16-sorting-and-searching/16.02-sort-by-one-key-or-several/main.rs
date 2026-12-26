// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.2.2
fn main() {
    let results: Vec<(&str, u32, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // one key: the name
    let mut by_name = results.clone();
    by_name.sort_by_key(|runner| runner.0);
    println!("by name:");
    for (index, (name, time, _)) in by_name.iter().enumerate() {
        println!("    {index}: {name} {time}");
    }

    // Takeaway 1: tuples compare field by field, so sort() orders by name
    let mut whole = results.clone();
    whole.sort();
    assert_eq!(whole, by_name);
    // Watch out: two sorts in a row, the last one is the main key
    let mut two_sorts = results.clone();
    two_sorts.sort_by_key(|runner| runner.1);
    two_sorts.sort_by_key(|runner| runner.0);
    assert_eq!(two_sorts, by_name);
    // Watch out: comparing inside sort_by works where &runner.0 does not
    let mut by_compare = results.clone();
    by_compare.sort_by(|left, right| left.0.cmp(right.0));
    assert_eq!(by_compare, by_name);

    several_keys();
    mixed_directions();
}

// Code 16.2.4
fn several_keys() {
    let results: Vec<(&str, u32, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // time first, then the name on a tie
    let mut by_time = results.clone();
    by_time.sort_by_key(|runner| (runner.1, runner.0));
    println!("by time, then name:");
    for (index, (name, time, _)) in by_time.iter().enumerate() {
        println!("    {index}: {name} {time}");
    }

    // Takeaway 3: then_with on two ascending keys gives the same order
    let mut with_then = results.clone();
    with_then.sort_by(|left, right| {
        left.1.cmp(&right.1).then_with(|| left.0.cmp(right.0))
    });
    assert_eq!(with_then, by_time);
    // Watch out: then takes a finished Ordering and sorts the same way
    let mut with_then_plain = results.clone();
    with_then_plain
        .sort_by(|left, right| left.1.cmp(&right.1).then(left.0.cmp(right.0)));
    assert_eq!(with_then_plain, by_time);
    // Watch out: without a tie-breaker, the tie keeps its input order
    let mut time_only = results.clone();
    time_only.sort_by_key(|runner| runner.1);
    assert_eq!(time_only[3].0, "John Smith");
    assert_eq!(time_only[4].0, "Sam");
    let mut sam_first = vec![results[2], results[0]];
    sam_first.sort_by_key(|runner| runner.1);
    assert_eq!(sam_first[0].0, "Sam");
}

// Code 16.2.6
use std::cmp::Reverse;

fn mixed_directions() {
    let results: Vec<(&str, u32, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // slowest first, then the youngest runner on a tie
    let mut slowest = results.clone();
    slowest.sort_by(|left, right| {
        right.1.cmp(&left.1).then_with(|| left.2.cmp(&right.2))
    });
    println!("slowest first, then youngest:");
    for (index, (name, time, age)) in slowest.iter().enumerate() {
        println!("    {index}: {name} {time} (age {age})");
    }

    // Takeaway 4: a tuple key with Reverse on one field sorts the same way
    let mut with_reverse = results.clone();
    with_reverse.sort_by_key(|runner| (Reverse(runner.1), runner.2));
    assert_eq!(with_reverse, slowest);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.8.2
fn main() {
    let mut times: Vec<u16> = vec![2655, 2710, 2899, 3012, 3012];

    match times.binary_search(&2899) {
        Ok(index) => println!("2899 found at index {index}"),
        Err(index) => println!("2899 missing, would go at index {index}"),
    }
    match times.binary_search(&2800) {
        Ok(index) => println!("2800 found at index {index}"),
        Err(index) => println!("2800 missing, would go at index {index}"),
    }
    // either side of the Result is a place that keeps the list sorted
    let insertion_index = match times.binary_search(&2800) {
        Ok(index) | Err(index) => index,
    };
    times.insert(insertion_index, 2800);
    println!("after inserting 2800: {times:?}");

    // Takeaway 1: the Err side already holds the insertion point
    assert_eq!(times.binary_search(&2750), Err(2));
    // Watch out: with duplicates, either 3012 may be found
    let sorted_times: [u16; 5] = [2655, 2710, 2899, 3012, 3012];
    let found = sorted_times.binary_search(&3012);
    assert!(found == Ok(3) || found == Ok(4));
    // partition_point gives the first 3012, and the count under 2700
    assert_eq!(sorted_times.partition_point(|&time| time < 3012), 3);
    assert_eq!(sorted_times.partition_point(|&time| time < 2700), 1);
    // Watch out: unsorted input reports 2899 as missing
    let race_order: [u16; 5] = [3012, 2655, 3012, 2710, 2899];
    assert!(race_order.binary_search(&2899).is_err());
    // Watch out: a value past the end gives Err(len)
    assert_eq!(times.binary_search(&4000), Err(6));

    by_key();
}

// Code 16.8.4
fn by_key() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("Mary", 2655, 41), ("Kim", 2710, 52), ("Alex", 2899, 38),
        ("John Smith", 3012, 34), ("Sam", 3012, 29),
    ];

    // the key closure picks the time; we search with the time itself
    match results.binary_search_by_key(&2710, |runner| runner.1) {
        Ok(index) => println!("2710 was run by {}", results[index].0),
        Err(_) => println!("nobody ran 2710"),
    }
    match results.binary_search_by_key(&2750, |runner| runner.1) {
        Ok(index) => println!("2750 was run by {}", results[index].0),
        Err(_) => println!("nobody ran 2750"),
    }

    // Takeaway 3: the missing time still has a place, index 2
    assert_eq!(results.binary_search_by_key(&2750, |runner| runner.1), Err(2));
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.9.2
fn main() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // find returns Some with a reference to the first match, or None
    match results.iter().find(|runner| runner.1 < 2700) {
        Some((name, time, _)) => println!("under 2700 s: {name} ({time} s)"),
        None => println!("under 2700 s: nobody"),
    }
    match results.iter().find(|runner| runner.1 < 2400) {
        Some((name, time, _)) => println!("under 2400 s: {name} ({time} s)"),
        None => println!("under 2400 s: nobody"),
    }

    // Takeaway 1: find hands back a reference into the list
    assert_eq!(results.iter().find(|runner| runner.1 < 2700), Some(&results[1]));
    assert_eq!(results.iter().find(|runner| runner.0 == "Kim"), Some(&("Kim", 2710, 52)));
    // Takeaway 2: no match is None
    assert_eq!(results.iter().find(|runner| runner.1 < 2400), None);
    // Watch out: find's closure gets &&u16 on a list of numbers
    let times: Vec<u16> = vec![3012, 2655, 3012, 2710, 2899];
    assert_eq!(times.iter().find(|&&time| time < 2700), Some(&2655));
    assert_eq!(times.iter().find(|time| **time < 2700), Some(&2655));
    assert_eq!(times.iter().position(|&time| time < 2700), Some(1));

    find_index();
}

// Code 16.9.4
fn find_index() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    match results.iter().position(|runner| runner.1 > 3000) {
        Some(index) => println!("first over 3000 s: index {index}"),
        None => println!("first over 3000 s: none"),
    }
    // rposition searches from the end and counts from the front
    match results.iter().rposition(|runner| runner.1 > 3000) {
        Some(index) => println!("last over 3000 s: index {index}"),
        None => println!("last over 3000 s: none"),
    }
    match results.iter().position(|runner| runner.1 > 3600) {
        Some(index) => println!("first over 3600 s: index {index}"),
        None => println!("first over 3600 s: none"),
    }

    // Takeaway 3: index 0 is John Smith and index 2 is Sam
    assert_eq!(results[0].0, "John Smith");
    assert_eq!(results.iter().rposition(|runner| runner.1 > 3000), Some(2));
    assert_eq!(results[2].0, "Sam");
    // Takeaway 4: no match is None, not -1
    assert_eq!(results.iter().position(|runner| runner.1 > 3600), None);
}

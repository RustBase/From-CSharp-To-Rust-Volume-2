// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.10.2
use std::cmp::Reverse;

fn main() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    let fastest = results.iter().min_by_key(|runner| runner.1);
    if let Some((name, time, _)) = fastest {
        println!("fastest: {name} ({time} s)");
    }
    let oldest = results.iter().max_by_key(|runner| runner.2);
    if let Some((name, _, age)) = oldest {
        println!("oldest: {name} ({age})");
    }
    // max_by_key keeps the last of a tie; Reverse with min_by_key the first
    let slowest = results.iter().min_by_key(|runner| Reverse(runner.1));
    if let Some((name, time, _)) = slowest {
        println!("slowest: {name} ({time} s)");
    }

    // Takeaway 1: the answers are references into the list
    assert_eq!(fastest, Some(&results[1]));
    // Takeaway 2 and Watch out: max_by_key gives Sam, the last of the tie
    assert_eq!(results.iter().max_by_key(|runner| runner.1).map(|runner| runner.0), Some("Sam"));
    assert_eq!(slowest.map(|runner| runner.0), Some("John Smith"));
    // Watch out: on a tie, min_by_key keeps the first, as MinBy does
    let same_age: Vec<(&str, u16, u8)> = vec![("John Smith", 3012, 34), ("Sam", 3012, 34)];
    assert_eq!(same_age.iter().min_by_key(|runner| runner.2).map(|runner| runner.0), Some("John Smith"));
    // Watch out: an empty list gives None
    let no_runners: Vec<(&str, u16, u8)> = Vec::new();
    assert_eq!(no_runners.iter().min_by_key(|runner| runner.1), None);

    float_keys();
}

// Code 16.10.4
fn float_keys() {
    let paces: [f64; 4] = [4.52, 4.43, f64::NAN, 5.02];

    // NaN marks a runner who did not finish; leave it out
    let mut finished: Vec<f64> = Vec::new();
    for pace in paces {
        if !pace.is_nan() {
            finished.push(pace);
        }
    }
    // f64 has no total order, so we pass total_cmp as the comparison
    let fastest = finished.iter().min_by(|left, right| left.total_cmp(right));
    if let Some(pace) = fastest {
        println!("fastest pace: {pace}");
    }
    let slowest = finished.iter().max_by(|left, right| left.total_cmp(right));
    if let Some(pace) = slowest {
        println!("slowest pace: {pace}");
    }

    // Watch out: total_cmp puts NaN after every number
    let with_nan = paces.iter().max_by(|left, right| left.total_cmp(right));
    assert!(with_nan.is_some_and(|pace| pace.is_nan()));
    let lowest = paces.iter().min_by(|left, right| left.total_cmp(right));
    assert_eq!(lowest, Some(&4.43));
}

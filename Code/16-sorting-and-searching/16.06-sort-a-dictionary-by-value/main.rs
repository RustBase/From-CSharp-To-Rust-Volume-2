// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.6.2
use std::collections::HashMap;

fn main() {
    let points: HashMap<&str, u16> = HashMap::from([
        ("John Smith", 40), ("Mary", 55), ("Sam", 40),
        ("Kim", 25), ("Alex", 55),
    ]);

    // copy references to the pairs into a list; the map has no order to sort
    let mut table: Vec<(&&str, &u16)> = Vec::new();
    for pair in &points {
        table.push(pair);
    }
    // most points first; the name settles a tie
    table.sort_by(|left, right| {
        right.1.cmp(left.1).then_with(|| left.0.cmp(right.0))
    });
    println!("season points:");
    for (index, (name, score)) in table.iter().enumerate() {
        println!("    {index}: {score} {name}");
    }

    // Takeaway 3: the map itself is unchanged and still usable
    assert_eq!(points.len(), 5);
    assert_eq!(points["Mary"], 55);
    // Watch out: by points alone, the ties are sorted but their order is not
    let mut by_points_only: Vec<(&&str, &u16)> = Vec::new();
    for pair in &points {
        by_points_only.push(pair);
    }
    by_points_only.sort_by(|left, right| right.1.cmp(left.1));
    assert_eq!(*by_points_only[0].1, 55);
    assert_eq!(*by_points_only[1].1, 55);
    assert_eq!(*by_points_only[4].0, "Kim");

    keep_the_table();
}

// Code 16.6.4
use std::cmp::Reverse;

fn keep_the_table() {
    let mut points: HashMap<&str, u16> = HashMap::from([
        ("John Smith", 40), ("Mary", 55), ("Sam", 40),
        ("Kim", 25), ("Alex", 55),
    ]);

    // copy the names and scores out, so the list does not borrow the map
    let mut table: Vec<(&str, u16)> = Vec::new();
    for (name, score) in &points {
        table.push((*name, *score));
    }
    table.sort_by_key(|&(name, score)| (Reverse(score), name));
    // the map may change now; the table keeps the old standings
    points.insert("Sam", 60);
    println!("leader: {} {}", table[0].0, table[0].1);
    println!("Sam now: {}", points["Sam"]);

    // Takeaway 4: the tuple key gives the same order as the then_with chain
    assert_eq!(
        table,
        [("Alex", 55), ("Mary", 55), ("John Smith", 40), ("Sam", 40), ("Kim", 25)]
    );
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.3.2
use std::collections::HashSet;

fn main() {
    let sheet = "John Smith, Mary, John Smith, Sam, Mary, Kim";
    let mut seen = HashSet::new();
    let mut names = Vec::new();
    for name in sheet.split(", ") {
        if seen.insert(name) {
            names.push(name);
        }
    }

    println!("sheet: {sheet}");
    for (index, name) in names.iter().enumerate() {
        println!("    {}. {name}", index + 1);
    }

    // Watch out: a set alone has the right names, not the order of the form
    let mut as_set = HashSet::new();
    as_set.extend(sheet.split(", "));
    assert_eq!(as_set.len(), 4);
    // Watch out: dedup only removes a repeat that sits next to the original
    let mut neighbors = Vec::new();
    for name in sheet.split(", ") {
        neighbors.push(name);
    }
    neighbors.dedup();
    assert_eq!(neighbors.len(), 6);
    neighbors.sort();
    neighbors.dedup();
    assert_eq!(neighbors, ["John Smith", "Kim", "Mary", "Sam"]);
    // Watch out: "Mary" and "mary" are two values unless the key is lowercased
    let messy = "Mary, mary, Sam";
    let mut exact = HashSet::new();
    exact.extend(messy.split(", "));
    assert_eq!(exact.len(), 3);
    let mut seen_lower = HashSet::new();
    let mut folded = Vec::new();
    for name in messy.split(", ") {
        if seen_lower.insert(name.to_lowercase()) {
            folded.push(name);
        }
    }
    assert_eq!(folded, ["Mary", "Sam"]);

    in_place();
}

// Code 14.3.4
fn in_place() {
    let mut names =
        vec!["John Smith", "Mary", "John Smith", "Sam", "Mary", "Kim"];
    let before = names.len();
    let mut seen = HashSet::new();
    names.retain(|name| seen.insert(*name));

    println!("repeats removed: {}", before - names.len());
    println!("kept: {}", names.join(", "));

    // Takeaway 3: retain and the loop give the same list
    assert_eq!(names, ["John Smith", "Mary", "Sam", "Kim"]);
}

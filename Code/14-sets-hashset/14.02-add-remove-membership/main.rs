// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.2.2
use std::collections::HashSet;

fn main() {
    let mut baking = HashSet::from(["John Smith", "Mary", "Sam", "Kim"]);

    for name in ["Alex", "John Smith"] {
        if baking.insert(name) {
            println!("    add {name}: added");
        } else {
            println!("    add {name}: already signed up");
        }
    }
    for name in ["Sam", "Sam"] {
        if baking.remove(name) {
            println!("    remove {name}: removed");
        } else {
            println!("    remove {name}: not signed up");
        }
    }
    println!("students: {}", baking.len());

    // Watch out: remove on a set returns a bool; take hands back the value
    assert_eq!(baking.take("Kim"), Some("Kim"));
    assert_eq!(baking.take("Kim"), None);
    // Watch out: to remove by a condition, use retain instead of a loop
    let mut knife_skills = HashSet::from(["Mary", "Kim", "Alex"]);
    knife_skills.retain(|name| !name.starts_with('A'));
    assert_eq!(knife_skills, HashSet::from(["Mary", "Kim"]));
    // Watch out: insert keeps the value already there and drops the new one
    let first = String::from("Mary");
    let second = String::from("Mary");
    let mut seen = HashSet::new();
    assert!(seen.insert(first.as_str()));
    assert!(!seen.insert(second.as_str()));
    let kept = seen.get("Mary").unwrap();
    assert!(std::ptr::eq(*kept, first.as_str()));
    // Watch out: replace swaps in the new value and returns the old one
    let old = seen.replace(second.as_str()).unwrap();
    assert!(std::ptr::eq(old, first.as_str()));

    membership();
}

// Code 14.2.4
fn membership() {
    let baking = HashSet::from(["Alex", "John Smith", "Kim", "Mary"]);

    for name in ["Mary", "Sam"] {
        if baking.contains(name) {
            println!("    {name} at the door: on the list");
        } else {
            println!("    {name} at the door: not on the list");
        }
    }
    let mut sorted = Vec::new();
    for name in &baking {
        sorted.push(*name);
    }
    sorted.sort();
    println!("baking: {}", sorted.join(", "));

    // Takeaway 3: contains accepts the name with or without &
    assert!(baking.contains(&"Mary"));
    // Takeaway 4: a set of owned Strings is searched with a plain &str
    let mut waiting_list: HashSet<String> = HashSet::new();
    assert!(waiting_list.insert(String::from("Sam")));
    assert!(!waiting_list.insert(String::from("Sam")));
    assert!(waiting_list.contains("Sam"));
    assert!(waiting_list.remove("Sam"));
    assert!(waiting_list.is_empty());
}

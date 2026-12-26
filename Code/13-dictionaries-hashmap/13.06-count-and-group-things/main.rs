// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.6.2
use std::collections::HashMap;

fn main() {
    let sales = "apples pears apples plums apples pears";
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for item in sales.split(' ') {
        *counts.entry(item).or_default() += 1;
    }

    let mut items = Vec::new();
    for item in counts.keys() {
        items.push(*item);
    }
    items.sort();
    for item in items {
        println!("    {item}: {}", counts[item]);
    }
    println!("different items: {}", counts.len());

    // Takeaway 2: or_insert(0) counts the same
    let mut by_zero: HashMap<&str, u32> = HashMap::new();
    for item in sales.split(' ') {
        *by_zero.entry(item).or_insert(0) += 1;
    }
    assert_eq!(by_zero, counts);
    // Takeaway 2: the C# read-then-write loop, translated, counts the same
    let mut two_lookups: HashMap<&str, u32> = HashMap::new();
    for item in sales.split(' ') {
        let count = two_lookups.get(item).copied().unwrap_or(0);
        two_lookups.insert(item, count + 1);
    }
    assert_eq!(two_lookups, counts);
    // Takeaway 3: sort on text compares bytes, so uppercase comes first
    let mut mixed = vec!["pears", "Plums", "apples"];
    mixed.sort();
    assert_eq!(mixed, vec!["Plums", "apples", "pears"]);

    group_things();
}

// Code 13.6.4
fn group_things() {
    let sales = [
        ("apples", 2), ("pears", 1), ("apples", 3),
        ("plums", 1), ("apples", 1), ("pears", 2),
    ];
    let mut groups: HashMap<&str, Vec<u32>> = HashMap::new();
    for (item, kilos) in sales {
        groups.entry(item).or_default().push(kilos);
    }

    let mut items = Vec::new();
    for item in groups.keys() {
        items.push(*item);
    }
    items.sort();
    for item in items {
        println!("    {item}: {:?}", groups[item]);
    }

    // Takeaway 5: inside each group, the values keep the order they came in
    assert_eq!(groups["apples"], vec![2, 3, 1]);
    assert_eq!(groups["pears"], vec![1, 2]);
    assert_eq!(groups.len(), 3);
    // Takeaway 6: or_insert_with(Vec::new) groups the same
    let mut with_new: HashMap<&str, Vec<u32>> = HashMap::new();
    for (item, kilos) in sales {
        with_new.entry(item).or_insert_with(Vec::new).push(kilos);
    }
    assert_eq!(with_new, groups);
    // Watch out: get_mut changes an existing list and skips a new key
    if let Some(kilos) = groups.get_mut("figs") {
        kilos.push(1);
    }
    assert!(!groups.contains_key("figs"));
}

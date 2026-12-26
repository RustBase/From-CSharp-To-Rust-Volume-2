// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.5.2
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);

    stock.entry("kiwis").or_insert(4);
    stock.entry("plums").or_insert(10);
    *stock.entry("apples").or_insert(0) += 6;
    stock.entry("pears").and_modify(|count| *count += 5).or_insert(5);

    for item in ["apples", "kiwis", "pears", "plums"] {
        println!("    {item}: {}", stock[item]);
    }

    // Takeaway 2: or_insert returns a reference to the value, old or new
    let figs = stock.entry("figs").or_insert(2);
    *figs += 1;
    assert_eq!(stock["figs"], 3);
    // Takeaway 3: and_modify on a missing key falls through to or_insert
    stock.entry("quinces").and_modify(|count| *count += 5).or_insert(5);
    assert_eq!(stock["quinces"], 5);
    // Watch out: and_modify alone adds nothing for a missing key
    stock.entry("dates").and_modify(|count| *count += 5);
    assert!(!stock.contains_key("dates"));
    // Watch out: or_insert builds its value even when the key is there
    let mut built = 0;
    stock.entry("apples").or_insert({
        built += 1;
        0
    });
    assert_eq!(built, 1);
    stock.entry("apples").or_insert_with(|| {
        built += 1;
        0
    });
    assert_eq!(built, 1);
    assert_eq!(stock["apples"], 18);
    // Watch out: a map with String keys wants an owned key in entry
    let mut owned: HashMap<String, u32> = HashMap::new();
    *owned.entry("apples".to_string()).or_insert(0) += 6;
    if let Some(count) = owned.get_mut("apples") {
        *count += 6;
    }
    assert_eq!(owned["apples"], 12);

    default_for_missing_keys();
}

// Code 13.5.4
fn default_for_missing_keys() {
    let restock = [("fruit", 3), ("veg", 2), ("fruit", 4)];
    let mut shelves: HashMap<&str, u32> = HashMap::new();
    for (aisle, crates) in restock {
        *shelves.entry(aisle).or_default() += crates;
    }
    for aisle in ["fruit", "veg", "bakery"] {
        let crates = shelves.get(aisle).copied().unwrap_or(0);
        println!("    {aisle}: {crates} crates");
    }
    println!("aisles stored: {}", shelves.len());

    // Takeaway 4: or_default starts a number at 0, like or_insert(0)
    let mut by_zero: HashMap<&str, u32> = HashMap::new();
    for (aisle, crates) in restock {
        *by_zero.entry(aisle).or_insert(0) += crates;
    }
    assert_eq!(by_zero, shelves);
    // Takeaway 5: or_insert_with(Vec::new) and or_default both start empty
    let mut lists: HashMap<&str, Vec<u32>> = HashMap::new();
    lists.entry("fruit").or_insert_with(Vec::new).push(3);
    lists.entry("veg").or_default().push(2);
    assert_eq!(lists["fruit"], vec![3]);
    assert_eq!(lists["veg"], vec![2]);
    // Takeaway 6: get with unwrap_or stored nothing; entry stores the default
    assert!(!shelves.contains_key("bakery"));
    shelves.entry("bakery").or_default();
    assert_eq!(shelves.get("bakery"), Some(&0));
    assert_eq!(shelves.len(), 3);
}

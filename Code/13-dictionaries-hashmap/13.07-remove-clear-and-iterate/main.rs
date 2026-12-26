// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.7.2
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);

    stock.retain(|_, count| *count > 0);
    println!("sold-out items removed, {} left", stock.len());
    if stock.remove("kiwis").is_none() {
        println!("kiwis: nothing to remove");
    }
    if let Some(count) = stock.remove("pears") {
        println!("pears removed (had {count}), {} left", stock.len());
    }
    stock.clear();
    let state = if stock.is_empty() { "empty" } else { "not empty" };
    println!("closed: {} left, {state}", stock.len());

    // Takeaway 3: remove_entry gives back the key as well
    let mut again: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);
    assert_eq!(again.remove_entry("pears"), Some(("pears", 7)));
    assert_eq!(again.remove("plums"), Some(0));
    assert_eq!(again.len(), 1);
    // Watch out: clear keeps the memory; shrink_to_fit gives it back
    let capacity = again.capacity();
    again.clear();
    assert_eq!(again.len(), 0);
    assert_eq!(again.capacity(), capacity);
    again.shrink_to_fit();
    assert_eq!(again.capacity(), 0);
    // Watch out: retain keeps the entries for which the closure is true
    let mut kept: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);
    kept.retain(|_, count| *count == 0);
    assert_eq!(kept.len(), 1);
    assert!(kept.contains_key("plums"));

    keys_and_values();
    pairs_and_change();
}

// Code 13.7.4
fn keys_and_values() {
    let stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);
    let mut items = Vec::new();
    for item in stock.keys() {
        items.push(*item);
    }
    items.sort();
    println!("items: {}", items.join(", "));
    let mut total = 0;
    for count in stock.values() {
        total += count;
    }
    println!("total kilos: {total}");

    // Watch out: every HashMap has its own random seed, so orders differ
    let letters = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let mut orders = Vec::new();
    for _ in 0..20 {
        let mut map = HashMap::new();
        for letter in letters {
            map.insert(letter, 0);
        }
        let mut order = Vec::new();
        for key in map.keys() {
            order.push(*key);
        }
        orders.push(order);
    }
    let mut all_same = true;
    for order in &orders {
        if *order != orders[0] {
            all_same = false;
        }
    }
    assert!(!all_same);
}

// Code 13.7.6
fn pairs_and_change() {
    let mut stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);
    for count in stock.values_mut() {
        *count += 5;
    }
    let mut pairs = Vec::new();
    for (item, count) in &stock {
        pairs.push((*item, *count));
    }
    pairs.sort();
    println!("after restocking:");
    for (item, count) in pairs {
        println!("    {item}: {count}");
    }

    // Takeaway 6: for (_, count) in &mut stock also writes through each value
    for (_, count) in &mut stock {
        *count -= 5;
    }
    assert_eq!(stock["apples"], 12);
    // Takeaway 6: for with no & consumes the map and hands out owned pairs
    let copy = stock.clone();
    let mut owned = Vec::new();
    for (item, count) in copy {
        owned.push((item, count));
    }
    owned.sort();
    assert_eq!(owned, vec![("apples", 12), ("pears", 7), ("plums", 0)]);
}

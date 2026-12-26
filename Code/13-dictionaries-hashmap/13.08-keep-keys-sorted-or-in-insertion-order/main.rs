// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.8.2
use indexmap::IndexMap;
use std::collections::BTreeMap;

fn main() {
    let mut stock: BTreeMap<&str, u32> =
        BTreeMap::from([("pears", 7), ("plums", 0), ("apples", 12)]);
    stock.insert("kiwis", 9);
    // the tree walks its keys in order, with no sort step
    for (item, count) in &stock {
        println!("    {item}: {count}");
    }
    if let Some((item, count)) = stock.first_key_value() {
        println!("first: {item} {count}");
    }
    if let Some((item, count)) = stock.last_key_value() {
        println!("last: {item} {count}");
    }

    // Takeaway 2: the ends are None for an empty map
    let empty: BTreeMap<&str, u32> = BTreeMap::new();
    assert_eq!(empty.first_key_value(), None);
    // Takeaway 3: range walks the keys from "k" up to, not including, "q"
    let mut from_k_to_p = Vec::new();
    for (item, count) in stock.range("k".."q") {
        from_k_to_p.push(format!("{item} {count}"));
    }
    assert_eq!(from_k_to_p, ["kiwis 9", "pears 7", "plums 0"]);
    // Takeaway 4: the HashMap methods work unchanged
    assert_eq!(stock.get("pears"), Some(&7));
    *stock.entry("plums").or_insert(0) += 3;
    assert_eq!(stock["plums"], 3);
    assert_eq!(stock.remove("kiwis"), Some(9));
    // Watch out: byte order puts capitals before lowercase
    let mixed = BTreeMap::from([("apples", 1), ("Zucchini", 2), ("Apples", 3)]);
    let mut keys = Vec::new();
    for item in mixed.keys() {
        keys.push(*item);
    }
    assert_eq!(keys, ["Apples", "Zucchini", "apples"]);

    keep_insertion_order();
    remove_keeping_order_or_not();
}

// Code 13.8.4
fn keep_insertion_order() {
    let mut deliveries: IndexMap<&str, u32> = IndexMap::new();
    deliveries.insert("pears", 7);
    deliveries.insert("apples", 12);
    deliveries.insert("plums", 0);
    deliveries.insert("kiwis", 9);
    // a second count for pears keeps its first position
    deliveries.insert("pears", 9);
    for (item, kilos) in &deliveries {
        println!("    {item}: {kilos}");
    }
    if let Some((item, kilos)) = deliveries.get_index(0) {
        println!("first delivery: {item} {kilos}");
    }
    if let Some(index) = deliveries.get_index_of("plums") {
        println!("plums is at index {index}");
    }

    // Takeaway 5: insert returns the old value and keeps the position
    assert_eq!(deliveries.insert("kiwis", 10), Some(9));
    assert_eq!(deliveries.get_index_of("kiwis"), Some(3));
    // Takeaway 6: a missing position or key is None
    assert_eq!(deliveries.get_index(99), None);
    assert_eq!(deliveries.get_index_of("figs"), None);
    // Watch out: to move pears to the end, take it out and insert it again
    deliveries.shift_remove("pears");
    deliveries.insert("pears", 9);
    assert_eq!(deliveries.get_index(3), Some((&"pears", &9)));
    // Watch out: == compares as maps, so the order does not count
    let one = IndexMap::from([("apples", 12), ("pears", 7)]);
    let two = IndexMap::from([("pears", 7), ("apples", 12)]);
    assert!(one == two);
}

// the keys in the map's own order, joined for printing
fn names(map: &IndexMap<&str, u32>) -> String {
    let mut parts = Vec::new();
    for item in map.keys() {
        parts.push(*item);
    }
    parts.join(", ")
}

// Code 13.8.6
fn remove_keeping_order_or_not() {
    let deliveries: IndexMap<&str, u32> = IndexMap::from([
        ("pears", 9), ("apples", 12), ("plums", 0), ("kiwis", 9),
    ]);

    // every later entry moves up one place
    let mut shifted = deliveries.clone();
    shifted.shift_remove("pears");
    println!("order kept: {}", names(&shifted));
    // the last entry moves into the hole
    let mut swapped = deliveries.clone();
    swapped.swap_remove("pears");
    println!("last moved in: {}", names(&swapped));

    // Takeaway 7: both return the value they removed
    let mut again = deliveries.clone();
    assert_eq!(again.shift_remove("apples"), Some(12));
    assert_eq!(again.swap_remove("figs"), None);
    assert_eq!(deliveries.len(), 4);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.1.2
use std::collections::HashMap;

fn main() {
    let stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);
    for item in ["apples", "pears", "plums"] {
        println!("    {item}: {}", stock[item]);
    }
    println!("items listed: {}", stock.len());

    let mut delivered: HashMap<&str, u32> = HashMap::new();
    delivered.insert("apples", 12);
    delivered.insert("pears", 7);
    println!("items delivered: {}", delivered.len());

    // Takeaway 2: insert added the two entries to the empty map
    assert_eq!(delivered["pears"], 7);
    delivered.insert("plums", 0);
    // Takeaway 4: == compares the pairs, whatever order they went in
    assert_eq!(delivered, stock);
    // Watch out: a repeated key in from() keeps the last value
    let twice: HashMap<&str, u32> = HashMap::from([("apples", 12), ("apples", 5)]);
    assert_eq!(twice.len(), 1);
    assert_eq!(twice["apples"], 5);
    // Takeaway 5: with_capacity reserves room, like new Dictionary<,>(100)
    let reserved: HashMap<&str, u32> = HashMap::with_capacity(100);
    assert!(reserved.capacity() >= 100);
    assert!(reserved.is_empty());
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

    from_pairs();
}

// Code 13.1.4
fn from_pairs() {
    let pairs = vec![("apples", 120), ("pears", 150)];
    let prices: HashMap<&str, u32> = pairs.into_iter().collect();
    for item in ["apples", "pears"] {
        println!("    {item}: {} cents", prices[item]);
    }

    let items = vec!["apples", "pears"];
    let cents = vec![120, 150];
    let zipped: HashMap<&str, u32> = items.into_iter().zip(cents).collect();
    let same = if zipped == prices { "yes" } else { "no" };
    println!("two lists give the same map: {same}");

    // Watch out: collect keeps the last value for a repeated key
    let repeated: HashMap<&str, u32> =
        vec![("apples", 120), ("apples", 99)].into_iter().collect();
    assert_eq!(repeated.len(), 1);
    assert_eq!(repeated["apples"], 99);
    // Watch out: zip stops at the end of the shorter list
    let three_items = vec!["apples", "pears", "plums"];
    let two_cents = vec![120, 150];
    let short: HashMap<&str, u32> =
        three_items.into_iter().zip(two_cents).collect();
    assert_eq!(short.len(), 2);
    assert!(!short.contains_key("plums"));
}

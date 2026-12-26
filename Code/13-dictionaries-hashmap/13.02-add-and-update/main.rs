// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.2.2
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);

    match stock.insert("apples", 20) {
        Some(old) => println!("apples: was {old}, now 20"),
        None => println!("apples: new, now 20"),
    }
    match stock.insert("kiwis", 4) {
        Some(old) => println!("kiwis: was {old}, now 4"),
        None => println!("kiwis: new, now 4"),
    }
    if stock.contains_key("pears") {
        println!("pears: already there, kept {}", stock["pears"]);
    } else {
        stock.insert("pears", 10);
    }

    for item in ["apples", "kiwis", "pears", "plums"] {
        println!("    {item}: {}", stock[item]);
    }

    // Takeaways 1 and 2: insert returns the old value, or None for a new key
    let mut scratch: HashMap<&str, u32> = HashMap::from([("apples", 12)]);
    assert_eq!(scratch.insert("apples", 20), Some(12));
    assert_eq!(scratch.insert("kiwis", 4), None);
    assert_eq!(scratch["apples"], 20);
    // Takeaway 3: insert on its own would have replaced the pears
    let mut replaced = stock.clone();
    replaced.insert("pears", 10);
    assert_eq!(replaced["pears"], 10);
    assert_eq!(stock["pears"], 7);
    // Watch out: a second insert replaces silently, where Add throws
    scratch.insert("kiwis", 9);
    assert_eq!(scratch["kiwis"], 9);
    assert_eq!(scratch.len(), 2);
    // Watch out: is_some() means the key was there and has been replaced
    assert!(scratch.insert("kiwis", 4).is_some());
    assert!(scratch.insert("figs", 2).is_none());
    // Takeaway 4: entry().or_insert adds only if missing, in one lookup
    scratch.entry("figs").or_insert(10);
    assert_eq!(scratch["figs"], 2);
}

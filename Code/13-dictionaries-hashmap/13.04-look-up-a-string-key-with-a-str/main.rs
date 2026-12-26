// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.4.2
use std::collections::HashMap;

fn main() {
    let delivered = [("apples", 12), ("pears", 7), ("plums", 0)];
    let mut stock: HashMap<String, u32> = HashMap::new();
    for (item, count) in delivered {
        stock.insert(item.to_string(), count);
    }

    if let Some(count) = stock.get("apples") {
        println!("apples: {count}");
    }
    let name = String::from("pears");
    if let Some(count) = stock.get(&name) {
        println!("{name}: {count}");
    }
    let wanted = "kiwis";
    match stock.get(wanted) {
        Some(count) => println!("{wanted}: {count}"),
        None => println!("{wanted}: not stocked"),
    }

    // Takeaway 1: a literal finds the String key, in get, [] and contains_key
    assert_eq!(stock.get("pears"), Some(&7));
    assert_eq!(stock["pears"], 7);
    assert!(stock.contains_key("plums"));
    // Takeaway 2: as_str() is the same lookup as &name
    assert_eq!(stock.get(name.as_str()), Some(&7));
    // Watch out: building a String just to look up works, but allocates
    assert_eq!(stock.get(&"pears".to_string()), Some(&7));
    // Watch out: a map of &str keys is looked up with as_str()
    let borrowed_keys: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);
    assert_eq!(borrowed_keys.get(name.as_str()), Some(&7));
    // Watch out: entry and insert take an owned String
    *stock.entry("kiwis".to_string()).or_insert(0) += 4;
    assert_eq!(stock["kiwis"], 4);
}

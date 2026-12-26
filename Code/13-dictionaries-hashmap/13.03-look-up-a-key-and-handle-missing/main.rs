// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.3.2
use std::collections::HashMap;

fn main() {
    let stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);

    for item in ["pears", "kiwis"] {
        match stock.get(item) {
            Some(count) => println!("    {item}: {count} in stock"),
            None => println!("    {item}: not stocked"),
        }
    }
    for item in ["plums", "kiwis"] {
        let listed =
            if stock.contains_key(item) { "listed" } else { "not listed" };
        println!("    {item}: {listed}");
    }
    println!("pears: {}", stock["pears"]);

    // Takeaway 1: get returns Some(&value) or None
    assert_eq!(stock.get("pears"), Some(&7));
    assert_eq!(stock.get("kiwis"), None);
    // Takeaway 1: if let reads only the found case
    if let Some(count) = stock.get("apples") {
        assert_eq!(*count, 12);
    }
    // Takeaway 2: plums are present with a value of 0
    assert!(stock.contains_key("plums"));
    assert_eq!(stock["plums"], 0);
    // Watch out: indexing a missing key panics
    std::panic::set_hook(Box::new(|_| {}));
    let missing = std::panic::catch_unwind(|| stock["kiwis"]);
    let _ = std::panic::take_hook();
    assert!(missing.is_err());
    // Watch out: copy the number out to keep it across a change to the map
    let mut changing = stock.clone();
    let pears = changing.get("pears").copied();
    changing.insert("kiwis", 4);
    assert_eq!(pears, Some(7));

    look_up_with_a_default();
}

// Code 13.3.4
fn look_up_with_a_default() {
    let stock: HashMap<&str, u32> =
        HashMap::from([("apples", 12), ("pears", 7), ("plums", 0)]);
    let pears = stock.get("pears").copied().unwrap_or(0);
    let kiwis = stock.get("kiwis").copied().unwrap_or(0);
    let kiwis_or_five = stock.get("kiwis").copied().unwrap_or(5);
    println!("pears: {pears}");
    println!("kiwis: {kiwis}");
    println!("kiwis (fallback 5): {kiwis_or_five}");

    let suppliers: HashMap<&str, &str> =
        HashMap::from([("apples", "Orchard"), ("pears", "Orchard")]);
    let supplier = suppliers.get("kiwis").copied().unwrap_or("unknown");
    println!("kiwis supplier: {supplier}");

    // Takeaway 6: the type's own default is 0 for a number, "" for text
    assert_eq!(stock.get("kiwis").copied().unwrap_or_default(), 0);
    assert_eq!(suppliers.get("kiwis").copied().unwrap_or_default(), "");
    // Takeaway 4: without copied, the fallback is a reference too
    let kiwis_ref: &u32 = stock.get("kiwis").unwrap_or(&0);
    assert_eq!(*kiwis_ref, 0);
    // Takeaway 7: a lookup with a default adds nothing to the map
    assert_eq!(stock.len(), 3);
    assert!(!stock.contains_key("kiwis"));
    // Watch out: unwrap_or computes its fallback even when the key is found
    let mut calls = 0;
    let _ = stock.get("pears").copied().unwrap_or({
        calls += 1;
        0
    });
    assert_eq!(calls, 1);
    let _ = stock.get("pears").copied().unwrap_or_else(|| {
        calls += 1;
        0
    });
    assert_eq!(calls, 1);
}

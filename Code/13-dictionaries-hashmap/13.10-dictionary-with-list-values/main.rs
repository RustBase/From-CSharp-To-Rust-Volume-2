// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.10.2
use std::collections::HashMap;

fn main() {
    let deliveries = [
        ("Orchard", "apples"), ("Hedgerow", "plums"), ("Orchard", "pears"),
    ];

    let mut suppliers: HashMap<&str, Vec<&str>> = HashMap::new();
    for (supplier, item) in deliveries {
        // or_default creates the inner list the first time
        suppliers.entry(supplier).or_default().push(item);
    }
    // get_mut lends the list inside the map, to change in place
    if let Some(items) = suppliers.get_mut("Hedgerow") {
        items.push("damsons");
    }
    for name in ["Hedgerow", "Orchard"] {
        println!("    {name}: {}", suppliers[name].join(", "));
    }

    // Takeaway 1: one entry per supplier
    assert_eq!(suppliers.len(), 2);
    assert_eq!(suppliers["Orchard"], ["apples", "pears"]);
    // Takeaway 2: get_mut of a missing supplier is None
    assert!(suppliers.get_mut("Fenland").is_none());
    // Watch out: an emptied inner list stays in the map until removed
    if let Some(items) = suppliers.get_mut("Orchard") {
        items.clear();
    }
    assert_eq!(suppliers.len(), 2);
    suppliers.retain(|_, items| !items.is_empty());
    assert_eq!(suppliers.len(), 1);

    read_one_item();
    move_between_lists();
}

// Code 13.10.4
fn read_one_item() {
    let suppliers: HashMap<&str, Vec<&str>> = HashMap::from([
        ("Orchard", vec!["apples", "pears"]),
        ("Hedgerow", vec!["plums", "damsons"]),
    ]);
    // None if either the supplier or the item is missing
    let second = suppliers.get("Orchard").and_then(|items| items.get(1));
    println!("Orchard's second item: {}", second.unwrap_or(&"none"));
    let missing = suppliers.get("Fenland").and_then(|items| items.first());
    println!("Fenland's first item: {}", missing.unwrap_or(&"none"));

    // Takeaway 3: the chain gives Some or None
    assert_eq!(second, Some(&"pears"));
    assert_eq!(missing, None);
    // Takeaway 4: indexing both levels panics when either is missing
    assert_eq!(suppliers["Orchard"][1], "pears");
    std::panic::set_hook(Box::new(|_| {}));
    let no_supplier = std::panic::catch_unwind(|| suppliers["Fenland"].len());
    let no_item = std::panic::catch_unwind(|| suppliers["Orchard"][5]);
    let _ = std::panic::take_hook();
    assert!(no_supplier.is_err() && no_item.is_err());
}

// Code 13.10.6
fn move_between_lists() {
    let mut suppliers: HashMap<&str, Vec<&str>> = HashMap::from([
        ("Orchard", vec!["apples", "pears"]),
        ("Hedgerow", vec!["plums", "damsons"]),
    ]);
    // both lists at once, each one None if its key is missing
    let [orchard, hedgerow] =
        suppliers.get_disjoint_mut(["Orchard", "Hedgerow"]);
    if let (Some(from), Some(to)) = (orchard, hedgerow) {
        if let Some(item) = from.pop() {
            to.push(item);
        }
    }
    for name in ["Hedgerow", "Orchard"] {
        println!("    {name}: {}", suppliers[name].join(", "));
    }

    // Takeaway 5 and Watch out: the same key twice panics
    assert_eq!(suppliers["Hedgerow"], ["plums", "damsons", "pears"]);
    std::panic::set_hook(Box::new(|_| {}));
    let same_twice = std::panic::catch_unwind(move || {
        let [_one, _two] = suppliers.get_disjoint_mut(["Orchard", "Orchard"]);
    });
    let _ = std::panic::take_hook();
    assert!(same_twice.is_err());
}

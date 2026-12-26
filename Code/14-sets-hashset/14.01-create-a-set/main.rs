// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.1.2
use std::collections::HashSet;

fn main() {
    let baking = HashSet::from(["John Smith", "Mary", "Sam", "Kim"]);

    let sheet = "John Smith, Mary, John Smith, Sam, Mary, Kim";
    let mut from_sheet = HashSet::new();
    from_sheet.extend(sheet.split(", "));

    let mut sorted = Vec::new();
    for name in &baking {
        sorted.push(*name);
    }
    sorted.sort();
    println!("baking: {}", sorted.join(", "));
    println!("students: {}", baking.len());
    let on_sheet = sheet.split(", ").count();
    println!("sheet: {on_sheet} names, {} students", from_sheet.len());

    // Takeaway 3: two sets are equal when they hold the same values
    assert_eq!(from_sheet, baking);
    // Takeaway 2: extend adds to what is already there, as UnionWith does
    from_sheet.extend(["Alex", "Mary"]);
    assert_eq!(from_sheet.len(), 5);
    // Takeaway 2: inserting one by one gives the same set
    let mut one_by_one = HashSet::new();
    for name in sheet.split(", ") {
        one_by_one.insert(name);
    }
    assert_eq!(one_by_one, baking);
    // Takeaway 5: with_capacity makes room before the set has to grow
    let roomy: HashSet<&str> = HashSet::with_capacity(20);
    assert!(roomy.is_empty());
    assert!(roomy.capacity() >= 20);

    // Watch out: a repeated value is dropped, with no error
    assert_eq!(HashSet::from(["Mary", "Mary"]).len(), 1);

    // Watch out: two sets of the same names need not walk them in one order
    let mut first_order = Vec::new();
    for name in &baking {
        first_order.push(*name);
    }
    let mut all_same = true;
    for _ in 0..20 {
        let again = HashSet::from(["John Smith", "Mary", "Sam", "Kim"]);
        let mut order = Vec::new();
        for name in &again {
            order.push(*name);
        }
        if order != first_order {
            all_same = false;
        }
    }
    assert!(!all_same);
}

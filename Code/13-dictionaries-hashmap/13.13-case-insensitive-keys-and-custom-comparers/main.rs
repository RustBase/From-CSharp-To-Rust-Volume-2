// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.13.2
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher};

// the one place that decides what "the same item" means
fn key(name: &str) -> String {
    name.to_lowercase()
}

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    for (name, kilos) in [("Apples", 12), ("pears", 7), ("Plums", 0)] {
        stock.insert(key(name), kilos);
    }
    for name in ["apples", "Apples", "APPLES"] {
        println!("    {name}: {}", stock[&key(name)]);
    }
    // the same key, so the existing entry is replaced
    stock.insert(key("APPLES"), 15);
    println!("after restocking APPLES: {}", stock[&key("apples")]);
    match stock.get(&key("Kiwis")) {
        Some(kilos) => println!("Kiwis: {kilos}"),
        None => println!("Kiwis: not stocked"),
    }

    // Takeaway 2: still three entries
    assert_eq!(stock.len(), 3);
    // Watch out: a lookup that skips key() finds nothing
    assert_eq!(stock.get("Apples"), None);
    // Watch out: another hasher changes the hashing, not the equality
    let mut hashed: HashMap<String, u32, BuildHasherDefault<DefaultHasher>> =
        HashMap::with_hasher(BuildHasherDefault::default());
    hashed.insert("Apples".to_string(), 12);
    assert_eq!(hashed.get("apples"), None);
    // Watch out: to_lowercase turns the Kelvin sign into a plain k
    assert_eq!(key("\u{212A}"), "k");
    assert_eq!(key("\u{C9}"), key("\u{E9}"));
    // to_ascii_lowercase changes A to Z only
    assert_ne!("\u{C9}".to_ascii_lowercase(), "\u{E9}");

    keep_the_first_spelling();
}

// Code 13.13.4
fn keep_the_first_spelling() {
    let typed = [("Apples", 12), ("pears", 7), ("Plums", 0), ("APPLES", 15)];
    // the value keeps the spelling first used next to the count
    let mut shelf: HashMap<String, (String, u32)> = HashMap::new();
    for (name, kilos) in typed {
        let entry = shelf.entry(key(name)).or_insert((name.to_string(), 0));
        entry.1 = kilos;
    }
    for item in ["apples", "pears", "plums"] {
        let (name, kilos) = &shelf[item];
        println!("    {name}: {kilos}");
    }

    // Takeaway 4: one entry for apples, first spelling, latest count
    assert_eq!(shelf.len(), 3);
    assert_eq!(shelf["apples"], ("Apples".to_string(), 15));
}

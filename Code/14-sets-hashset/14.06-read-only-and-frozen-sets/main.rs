// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.6.2
use std::collections::HashSet;

// the & parameter can only read the set
fn is_allergen(allergens: &HashSet<&str>, ingredient: &str) -> bool {
    allergens.contains(ingredient)
}

fn main() {
    // no mut: the set cannot change after this line
    let allergens = HashSet::from(["peanuts", "milk", "eggs"]);
    // the set has no order, so a sorted Vec prints it
    let mut listed = Vec::new();
    for name in &allergens {
        listed.push(*name);
    }
    listed.sort();
    println!("allergens: {}", listed.join(", "));

    let ingredients = ["flour", "eggs", "sugar", "milk"];
    for (index, ingredient) in ingredients.iter().enumerate() {
        let found = is_allergen(&allergens, ingredient);
        let word = if found { "allergen" } else { "fine" };
        println!("    ingredient {index}: {ingredient}, {word}");
    }

    // Takeaway 2: the function answered from the borrowed set
    assert!(is_allergen(&allergens, "eggs"));
    assert!(!is_allergen(&allergens, "flour"));
    // Watch out: a changed copy is a clone, and the original stays
    let mut with_soy = allergens.clone();
    assert!(with_soy.insert("soy"));
    assert_eq!(allergens.len(), 3);
    assert_eq!(with_soy.len(), 4);
    // Watch out: moving the set into a let mut binding makes it changeable
    let mut editable = allergens;
    assert!(editable.insert("soy"));
    assert_eq!(editable.len(), 4);
}

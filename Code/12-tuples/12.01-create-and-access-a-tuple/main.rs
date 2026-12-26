// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.1.2
fn main() {
    let bakery = ("Bakery", 3, 4);
    println!("stop: {} at ({}, {})", bakery.0, bakery.1, bakery.2);

    let library: (&str, i32, i32) = ("Library", -2, 5);
    println!("stop: {} at ({}, {})", library.0, library.1, library.2);

    let blocks = bakery.1 + bakery.2;
    println!("{} is {} blocks from the depot", bakery.0, blocks);

    // Takeaway 1: positions count from zero
    assert_eq!(bakery.0, "Bakery");
    assert_eq!(bakery.2, 4);
    // Takeaway 2: the numbers were inferred as i32
    let typed: (&str, i32, i32) = bakery;
    assert_eq!(blocks, 7_i32);
    // Takeaway 3: the written type lists element types only
    assert_eq!(library.0, "Library");
    // Watch out: {:?} puts the text in quotes
    assert_eq!(format!("{typed:?}"), r#"("Bakery", 3, 4)"#);
    assert_eq!(format!("{library:?}"), r#"("Library", -2, 5)"#);
    // Watch out: a one-element tuple needs a trailing comma
    let depot_x = (0,);
    assert_eq!(depot_x.0, 0);
    assert_eq!(format!("{depot_x:?}"), "(0,)");
    // Watch out: two tuples are equal when their elements are
    assert_eq!(library, ("Library", -2, 5));
}

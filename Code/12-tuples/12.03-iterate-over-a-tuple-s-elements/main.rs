// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.3.2
fn main() {
    let bakery = ("Bakery", 3, 4);

    // each element has its own type, so each one is read by position
    println!("    element 0: {}", bakery.0);
    println!("    element 1: {}", bakery.1);
    println!("    element 2: {}", bakery.2);
    let blocks = blocks_from_depot(bakery);
    println!("{} is {blocks} blocks from the depot", bakery.0);

    // Takeaway 1: each element keeps its own type
    let _: &str = bakery.0;
    let _: i32 = bakery.1;
    // Takeaway 2: the array holds the two coordinates in order
    let coordinates = [bakery.1, bakery.2];
    assert_eq!(coordinates.len(), 2);
    assert_eq!(blocks, 7);
    // Watch out: into() turns a tuple of one type into an array and back
    let into_array: [i32; 2] = (bakery.1, bakery.2).into();
    assert_eq!(into_array, [3, 4]);
    let back: (i32, i32) = into_array.into();
    assert_eq!(back, (3, 4));

    keep_an_array();
}

fn blocks_from_depot(stop: (&str, i32, i32)) -> i32 {
    // the two coordinates share one type, so they fit in an array
    let coordinates = [stop.1, stop.2];
    let mut blocks = 0;
    for coordinate in coordinates {
        blocks += coordinate.abs();
    }
    blocks
}

// Code 12.3.4
fn keep_an_array() {
    let library: (&str, [i32; 2]) = ("Library", [-2, 5]);

    let mut blocks = 0;
    for coordinate in library.1 {
        blocks += coordinate.abs();
    }
    println!("{} is {blocks} blocks from the depot", library.0);

    // Takeaway 3: the loop runs over the array inside the tuple
    assert_eq!(blocks, 7);
    assert_eq!(library.1, [-2, 5]);
}

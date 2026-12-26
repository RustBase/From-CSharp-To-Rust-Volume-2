// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.7.2
fn main() {
    // every element is Copy, so assignment copies the tuple
    let bakery = ("Bakery", 3, 4);
    let mut next_door = bakery;
    next_door.1 += 1;
    println!("bakery: ({}, {}, {})", bakery.0, bakery.1, bakery.2);
    println!("next door: ({}, {}, {})", next_door.0, next_door.1, next_door.2);

    // Takeaway 1: the copy is independent
    assert_eq!(bakery, ("Bakery", 3, 4));
    assert_eq!(next_door, ("Bakery", 4, 4));

    share_a_tuple();
}

// Code 12.7.4
fn share_a_tuple() {
    // a String inside makes the tuple move, not copy
    let library = (String::from("Library"), -2, 5);
    let route_end = library;
    println!(
        "route ends at: ({}, {}, {})",
        route_end.0, route_end.1, route_end.2
    );
    // a borrow lends the one tuple
    let stop = &route_end;
    println!("shared stop: {}", stop.0);
    let same = std::ptr::eq(stop, &route_end);
    println!("same tuple: {}", if same { "yes" } else { "no" });

    // Takeaway 3: clone makes a second, equal tuple in another place
    let kept = route_end.clone();
    assert_eq!(kept, route_end);
    assert!(!std::ptr::eq(&kept, &route_end));
    // Watch out: == compares the elements, always
    assert!(kept == (String::from("Library"), -2, 5));
    // Watch out: moving one element out leaves the others readable
    let parked = kept;
    let name = parked.0;
    assert_eq!(name, "Library");
    assert_eq!(parked.1, -2);
    // Watch out: borrowing the element leaves the tuple whole
    let borrowed = &route_end.0;
    assert_eq!(borrowed, "Library");
    assert_eq!(route_end.2, 5);
}

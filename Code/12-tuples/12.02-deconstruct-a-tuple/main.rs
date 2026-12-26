// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.2.2
fn main() {
    let bakery = ("Bakery", 3, 4);
    let (name, east, north) = bakery;
    println!("{name} is at ({east}, {north})");

    let leg = (("Depot", 0, 0), ("Bakery", 3, 4));
    let ((from, ..), (to, to_east, to_north)) = leg;
    println!("leg: {from} -> {to}, ending at ({to_east}, {to_north})");

    let stops = vec![("Depot", 0, 0), ("Bakery", 3, 4), ("Library", -2, 5)];
    for (index, (stop_name, _, stop_north)) in stops.iter().enumerate() {
        println!("    stop {index}: {stop_name}, {stop_north} blocks north");
    }

    // Takeaway 2: `..` skips the same elements as one `_` for each
    let ((from_again, _, _), _) = leg;
    assert_eq!(from, from_again);
    // Takeaway 3: the names in the loop are references into the list
    for (_, (stop_name, _, stop_north)) in stops.iter().enumerate() {
        let _: &&str = stop_name;
        let _: &i32 = stop_north;
    }
    // Watch out: `..` once in each nested tuple is fine
    let ((first_stop, ..), (.., last_north)) = leg;
    assert_eq!((first_stop, last_north), ("Depot", 4));
    // Watch out: *stop_north, or a & in front of the pattern, gives an i32
    let mut far_north: u8 = 0;
    for (_, &(_, _, stop_north)) in stops.iter().enumerate() {
        if stop_north > 4 {
            far_north += 1;
        }
    }
    assert_eq!(far_north, 1);
    // Watch out: deconstruction goes by position, not by name
    let (_, north, east) = bakery;
    assert_eq!((east, north), (4, 3));

    parameter_list();
}

// Code 12.2.4
// a leg is two stops, each a name and two coordinates
fn leg_blocks(
    ((_, from_east, from_north), (_, to_east, to_north)):
        ((&str, i32, i32), (&str, i32, i32)),
) -> i32 {
    (to_east - from_east).abs() + (to_north - from_north).abs()
}

fn parameter_list() {
    let next_leg = (("Bakery", 3, 4), ("Library", -2, 5));
    let start = next_leg.0.0;
    let end = next_leg.1.0;
    println!("{start} -> {end}: {} blocks", leg_blocks(next_leg));

    // Takeaway 5: .0.0 is position 0 of position 0
    assert_eq!((start, end), ("Bakery", "Library"));
    assert_eq!(leg_blocks(next_leg), 6);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.4.2
fn nearest_stop(
    stops: &[(&str, i32, i32)], from: (i32, i32),
) -> (String, u32) {
    let mut nearest = (String::new(), u32::MAX);
    for &(name, east, north) in stops {
        let blocks = east.abs_diff(from.0) + north.abs_diff(from.1);
        if blocks < nearest.1 {
            nearest = (name.to_string(), blocks);
        }
    }
    nearest
}

fn main() {
    let stops = vec![("Depot", 0, 0), ("Bakery", 3, 4), ("Library", -2, 5)];

    let (name, blocks) = nearest_stop(&stops, (1, 3));
    println!("nearest to (1, 3): {name}, {blocks} blocks");
    let best = nearest_stop(&stops, (0, 5));
    println!("nearest to (0, 5): {}, {} blocks", best.0, best.1);

    // Takeaway 1 and 3: the answer is an owned (String, u32)
    let owned: (String, u32) = nearest_stop(&stops, (1, 3));
    assert_eq!(owned, (String::from("Bakery"), 3));
    // Takeaway 2: positions, no names
    assert_eq!((best.0.as_str(), best.1), ("Library", 2));
    // Watch out: on an empty route the starting values come back
    assert_eq!(nearest_stop(&[], (1, 3)), (String::new(), u32::MAX));
    assert_eq!(u32::MAX, 4294967295);

    option();
}

// Code 12.4.4
fn nearest_stop_or_none(
    stops: &[(&str, i32, i32)], from: (i32, i32),
) -> Option<(String, u32)> {
    if stops.is_empty() {
        return None;
    }
    let mut nearest = (String::new(), u32::MAX);
    for &(name, east, north) in stops {
        let blocks = east.abs_diff(from.0) + north.abs_diff(from.1);
        if blocks < nearest.1 {
            nearest = (name.to_string(), blocks);
        }
    }
    Some(nearest)
}

fn option() {
    let stops = vec![("Depot", 0, 0), ("Bakery", 3, 4), ("Library", -2, 5)];
    if let Some((name, blocks)) = nearest_stop_or_none(&stops, (1, 3)) {
        println!("nearest on the route: {name}, {blocks} blocks");
    }
    if nearest_stop_or_none(&[], (1, 3)).is_none() {
        println!("nearest on an empty route: none");
    }

    // Takeaway 4: the Option holds the whole tuple
    let found = nearest_stop_or_none(&stops, (1, 3));
    assert_eq!(found, Some((String::from("Bakery"), 3)));
    assert_eq!(nearest_stop_or_none(&[], (1, 3)), None);
}

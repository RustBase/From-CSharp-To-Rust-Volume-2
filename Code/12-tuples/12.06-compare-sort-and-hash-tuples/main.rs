// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.6.2
use std::cmp::Ordering;
use std::collections::HashMap;

fn main() {
    let florist = (3, 1);
    let bakery = (3, 4);
    let library = (-2, 5);
    let depot = (0, 0);

    // < goes element by element: 3 ties 3, then 1 < 4
    let florist_first = if florist < bakery { "yes" } else { "no" };
    println!("florist before bakery: {florist_first}");
    // -2 < 0 decides at once
    let library_first = if library < depot { "yes" } else { "no" };
    println!("library before depot: {library_first}");
    let same = if bakery == (3, 4) { "yes" } else { "no" };
    println!("bakery is at (3, 4): {same}");

    // Takeaway 2: cmp gives an Ordering where CompareTo gives an int
    assert_eq!(florist.cmp(&bakery), Ordering::Less);
    assert_eq!(bakery.cmp(&(3, 4)), Ordering::Equal);
    assert!(florist != bakery);
    // Watch out: the first element decides, not the distance
    assert!(library < depot);
    let far: (i32, i32) = library;
    assert_eq!(far.0.abs() + far.1.abs(), 7);

    sort_squares();
    count_deliveries();
}

// Code 12.6.4
fn sort_squares() {
    let mut squares: Vec<(i32, i32)> = vec![(3, 4), (-2, 5), (0, 0), (3, 1)];
    // by the first element, then by the second
    squares.sort();
    for (index, square) in squares.iter().enumerate() {
        println!("    square {index}: {square:?}");
    }

    // Takeaway 3: sort and < agree on the order
    assert!(squares[0] < squares[1] && squares[2] < squares[3]);
    // Takeaway 4: {:?} prints a tuple as C# prints a ValueTuple
    assert_eq!(format!("{:?}", squares[0]), "(-2, 5)");
    // Watch out: NaN is not equal to itself, so f64 has no Ord, Eq or Hash
    let not_a_number = f64::NAN;
    assert!(not_a_number != not_a_number);
    // Watch out: a tuple of f64 still has == and <
    assert!((0.5, 1.5) < (0.5, 2.5));
}

// Code 12.6.6
fn count_deliveries() {
    let deliveries = [(3, 4), (-2, 5), (3, 4), (3, 1), (3, 4), (-2, 5)];
    let mut counts: HashMap<(i32, i32), u32> = HashMap::new();
    for square in deliveries {
        let count = *counts.get(&square).unwrap_or(&0);
        counts.insert(square, count + 1);
    }

    let squares = [(-2, 5), (0, 0), (3, 1), (3, 4)];
    for square in squares {
        let count = counts.get(&square).unwrap_or(&0);
        println!("    deliveries at {square:?}: {count}");
    }

    // Takeaways 5 and 6: one entry per square, a missing square reads as 0
    assert_eq!(counts.len(), 3);
    assert_eq!(counts.get(&(3, 4)), Some(&3));
    assert_eq!(counts.get(&(0, 0)), None);
    // Watch out: insert takes the key itself, get borrows it
    counts.insert((0, 0), 1);
    assert_eq!(counts.get(&(0, 0)), Some(&1));
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.12.2
use std::cmp::Ordering;

// veterans (40 and over) first, then by time, then by name
fn veterans_first(left: &(&str, u16, u8), right: &(&str, u16, u8)) -> Ordering {
    (right.2 >= 40)
        .cmp(&(left.2 >= 40))
        .then_with(|| left.1.cmp(&right.1))
        .then_with(|| left.0.cmp(right.0))
}

fn main() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    let mut board = results.clone();
    board.sort_by(veterans_first);
    println!("noticeboard:");
    for (place, (name, time, age)) in board.iter().enumerate() {
        println!("    place {place}: {name} ({age}, {time} s)");
    }

    // Takeaway 2: false sorts before true, so the flags are compared right to left
    assert!(false < true);
    assert_eq!(veterans_first(&results[1], &results[4]), Ordering::Less);
    // Takeaway 3: the same function serves binary_search_by on the board
    let kim = ("Kim", 2710, 52);
    assert_eq!(board.binary_search_by(|runner| veterans_first(runner, &kim)), Ok(1));
    // Watch out: reverse() turns the whole order round
    let mut reversed = results.clone();
    reversed.sort_by(|left, right| veterans_first(left, right).reverse());
    let mut swapped = results.clone();
    swapped.sort_by(|left, right| veterans_first(right, left));
    assert_eq!(reversed, swapped);
    assert_eq!(reversed[0].0, "Sam");
    // Watch out: sort_by is stable; time alone keeps John Smith before Sam
    let mut by_time = results.clone();
    by_time.sort_by(|left, right| left.1.cmp(&right.1));
    assert_eq!(by_time[3].0, "John Smith");
    assert_eq!(by_time[4].0, "Sam");

    reuse();
}

// Code 16.12.4
fn reuse() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // min_by and max_by take the same function through a closure
    let top = results.iter().min_by(|left, right| veterans_first(left, right));
    let end = results.iter().max_by(|left, right| veterans_first(left, right));
    if let Some((name, _, _)) = top {
        println!("top of the board: {name}");
    }
    if let Some((name, _, _)) = end {
        println!("end of the board: {name}");
    }
}

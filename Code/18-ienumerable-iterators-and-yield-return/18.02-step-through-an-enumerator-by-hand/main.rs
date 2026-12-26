// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.2.2
fn main() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    let mut iterator = transactions.iter();
    if let Some(&(day, amount)) = iterator.next() {
        println!("first: day {day}, {amount}");
    }
    if let Some(&(day, amount)) = iterator.next() {
        println!("second: day {day}, {amount}");
    }
    let mut position = 2;
    while let Some(&(day, amount)) = iterator.next() {
        println!("    transaction {position}: day {day}, {amount}");
        position += 1;
    }

    // Takeaway 3: after the end, next() keeps answering None
    assert_eq!(iterator.next(), None);
    assert_eq!(iterator.next(), None);
    // Watch out: no Reset; a new iter() starts again from the first item
    let mut again = transactions.iter();
    assert_eq!(again.next(), Some(&(1, 120)));
    // Watch out: match covers both answers next() can give
    let mut empty = transactions[..0].iter();
    let text = match empty.next() {
        Some(&(day, _)) => format!("day {day}"),
        None => String::from("no transactions"),
    };
    assert_eq!(text, "no transactions");
    // Watch out: fuse() promises None after the first None
    let mut fused = transactions[5..].iter().fuse();
    assert_eq!(fused.next(), Some(&(5, -60)));
    assert_eq!(fused.next(), None);
    assert_eq!(fused.next(), None);

    hand_the_rest_to_for();
}

// Code 18.2.4
fn hand_the_rest_to_for() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    let mut rest = transactions.iter();
    if let Some(&(day, amount)) = rest.next() {
        println!("opening line: day {day}, {amount}");
    }
    let mut later = 0;
    // for carries on from where next() left the iterator
    for &(_, amount) in rest {
        later += amount;
    }
    println!("rest of the month: {later}");

    // Takeaway 4: the loop added the five amounts after the first
    assert_eq!(later, -45 - 30 + 200 - 15 - 60);
    // Watch out: by_ref() lends the iterator to the loop and keeps it usable
    let mut kept = transactions.iter();
    for &(day, _) in kept.by_ref() {
        if day == 2 {
            break;
        }
    }
    assert_eq!(kept.next(), Some(&(4, 200)));
}

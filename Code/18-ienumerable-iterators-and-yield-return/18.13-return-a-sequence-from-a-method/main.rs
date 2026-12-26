// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.13.2
use std::any::type_name_of_val;

fn payments(transactions: &[(u8, i32)]) -> impl Iterator<Item = (u8, i32)> {
    transactions.iter().copied().filter(|(_, amount)| *amount < 0)
}

// "day 1 -45, day 2 -30"
fn describe(items: impl Iterator<Item = (u8, i32)>) -> String {
    let texts: Vec<String> =
        items.map(|(day, amount)| format!("day {day} {amount}")).collect();
    texts.join(", ")
}

fn main() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    println!("payments: {}", describe(payments(&transactions)));

    // Takeaway 1: behind impl Iterator is the real Filter type
    let returned = payments(&transactions);
    assert!(type_name_of_val(&returned).contains("Filter<"));
    assert_eq!(returned.collect::<Vec<_>>(), [(1, -45), (2, -30), (4, -15), (5, -60)]);
    // Takeaway 2: payments only borrowed the array
    assert_eq!(transactions.len(), 6);
    assert_eq!(payments(&transactions).next(), Some((1, -45)));

    a_different_iterator_per_branch();
}

// Code 18.13.4
fn pick(
    transactions: Vec<(u8, i32)>,
    kind: &str,
) -> Box<dyn Iterator<Item = (u8, i32)>> {
    let all = transactions.into_iter();
    match kind {
        "payments" => Box::new(all.filter(|(_, amount)| *amount < 0)),
        "deposits" => Box::new(all.filter(|(_, amount)| *amount > 0)),
        _ => Box::new(all),
    }
}

fn a_different_iterator_per_branch() {
    // day of the month, amount in euros
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    println!("deposits: {}", describe(pick(transactions.to_vec(), "deposits")));
    let count = pick(transactions.to_vec(), "all").count();
    println!("all: {count} transactions");

    // Takeaway 3: the boxed payments are the same as the plain ones
    let boxed: Vec<(u8, i32)> = pick(transactions.to_vec(), "payments").collect();
    let plain: Vec<(u8, i32)> = payments(&transactions).collect();
    assert_eq!(boxed, plain);
    // Takeaway 3: the box hides which iterator is inside
    let boxed_all = pick(transactions.to_vec(), "all");
    assert!(type_name_of_val(&boxed_all).contains("dyn core::iter::traits::iterator::Iterator"));
    // Takeaway 4: describe takes the box as well as the plain iterator
    assert_eq!(describe(boxed_all), describe(transactions.iter().copied()));
}

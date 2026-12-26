// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.10.2
use std::iter;

struct StatementReader {
    lines: Vec<String>,
    position: usize,
}

impl Iterator for StatementReader {
    type Item = (u8, i32);
    fn next(&mut self) -> Option<(u8, i32)> {
        let line = self.lines.get(self.position)?;
        if line == "END" {
            return None;
        }
        self.position += 1;
        let (day, amount) = line.split_once(' ').unwrap();
        Some((day.parse().unwrap(), amount.parse().unwrap()))
    }
}

fn main() {
    let lines = ["01 +120", "01 -45", "END", "02 -30"].map(String::from);
    let reader = StatementReader { lines: Vec::from(lines), position: 0 };
    for (index, (day, amount)) in reader.enumerate() {
        println!("    transaction {index}: day {day}, {amount}");
    }

    // Takeaway 1: the struct keeps its state between calls of next
    let lines = ["01 +120", "01 -45", "END", "02 -30"].map(String::from);
    let mut by_hand = StatementReader {
        lines: Vec::from(lines.clone()),
        position: 0,
    };
    assert_eq!(by_hand.next(), Some((1, 120)));
    assert_eq!(by_hand.position, 1);
    assert_eq!(by_hand.next(), Some((1, -45)));
    // Takeaway 2: after END it keeps returning None, "02 -30" is never read
    assert_eq!(by_hand.next(), None);
    assert_eq!(by_hand.next(), None);
    assert_eq!(by_hand.position, 2);
    // Takeaway 2: adapters work on it like on any iterator
    let reader = StatementReader { lines: Vec::from(lines.clone()), position: 0 };
    let total: i32 = reader.map(|(_, amount)| amount).sum();
    assert_eq!(total, 75);
    // Takeaway 2: the same sequence from take_while and map
    let chained: Vec<(u8, i32)> = lines
        .iter()
        .take_while(|line| *line != "END")
        .map(|line| {
            let (day, amount) = line.split_once(' ').unwrap();
            (day.parse().unwrap(), amount.parse().unwrap())
        })
        .collect();
    assert_eq!(chained, [(1, 120), (1, -45)]);
    // Watch out: a check in the function that builds the reader runs at the call
    std::panic::set_hook(Box::new(|_| {}));
    let at_call = std::panic::catch_unwind(|| {
        let _reader = read_statement_checked(Vec::new());
    });
    let _ = std::panic::take_hook();
    assert!(at_call.is_err());
    // Watch out: a closure with state is fed one value at a time
    let mut balance = 500;
    let mut push = |amount: i32| {
        balance += amount;
        balance
    };
    assert_eq!((push(120), push(-45)), (620, 575));
    assert_eq!(balance, 575);

    from_fn_counter();
    successors_goals();
}

fn read_statement_checked(lines: Vec<String>) -> StatementReader {
    assert!(!lines.is_empty(), "empty statement");
    StatementReader { lines, position: 0 }
}

// Code 18.10.4
fn from_fn_counter() {
    let mut next_number = 1001;
    // the closure runs once per item, Some is the yield return
    let numbers: Vec<u32> = iter::from_fn(|| {
        let number = next_number;
        next_number += 1;
        Some(number)
    })
    .take(3)
    .collect();
    println!("statement numbers: {numbers:?}");
    println!("next free number: {next_number}");

    // Takeaway 3: an open range gives the same three numbers
    assert_eq!((1001..).take(3).collect::<Vec<u32>>(), numbers);
}

// Code 18.10.6
fn successors_goals() {
    // each goal is worked out from the one before
    let goals: Vec<u32> = iter::successors(Some(50), |goal| {
        if *goal <= 1000 { Some(goal * 2) } else { None }
    })
    .collect();
    println!("savings goals: {goals:?}");

    // Watch out: successors computes one item ahead
    let mut calls = 0;
    let first_three: Vec<u32> = iter::successors(Some(50), |goal| {
        calls += 1;
        Some(goal * 2)
    })
    .take(3)
    .collect();
    assert_eq!(first_three, [50, 100, 200]);
    assert_eq!(calls, 3);
    // Watch out: so a step past the last wanted item can overflow and panic
    std::panic::set_hook(Box::new(|_| {}));
    let ahead = std::panic::catch_unwind(|| {
        iter::successors(Some(1u8), |num| Some(num * 2)).take(8).count()
    });
    let _ = std::panic::take_hook();
    assert!(ahead.is_err());
    // Watch out: checked_mul ends the sequence instead
    let powers: Vec<u8> = iter::successors(Some(1u8), |num| num.checked_mul(2)).collect();
    assert_eq!(powers, [1, 2, 4, 8, 16, 32, 64, 128]);
}

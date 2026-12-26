// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.11.2
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // sort a copy, then keep the first three
    let mut fastest = results.clone();
    fastest.sort_by_key(|runner| runner.1);
    fastest.truncate(3);
    println!("three fastest:");
    for (place, (name, time, _)) in fastest.iter().enumerate() {
        println!("    place {place}: {name} ({time} s)");
    }
    let mut oldest = results.clone();
    oldest.sort_by_key(|runner| Reverse(runner.2));
    oldest.truncate(3);
    println!("three oldest:");
    for (place, (name, _, age)) in oldest.iter().enumerate() {
        println!("    place {place}: {name} ({age})");
    }

    // Takeaway 1: results keeps its registration order
    assert_eq!(results[0].0, "John Smith");
    // Watch out: a tie at the cut; the stable sort keeps John Smith
    let mut four = results.clone();
    four.sort_by_key(|runner| runner.1);
    four.truncate(4);
    assert_eq!(four[3].0, "John Smith");
    // Watch out: truncate past the end keeps all five
    let mut all = results.clone();
    all.truncate(10);
    assert_eq!(all.len(), 5);

    cut_off();
    as_they_arrive();
}

// Code 16.11.4
fn cut_off() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // moves the third fastest to index 2 without sorting either side
    let mut picked = results.clone();
    picked.select_nth_unstable_by_key(2, |runner| runner.1);
    let (name, time, _) = picked[2];
    println!("podium cut-off: {name} ({time} s)");

    // Takeaway 2: the two in front are the two fastest, in some order
    for runner in &picked[..2] {
        assert!(runner.1 < 2899);
    }
    for runner in &picked[3..] {
        assert!(runner.1 > 2899);
    }
    // Watch out: select_nth_unstable past the end panics
    std::panic::set_hook(Box::new(|_| {}));
    let mut too_far = results.clone();
    let outcome = std::panic::catch_unwind(move || {
        too_far.select_nth_unstable_by_key(5, |runner| runner.1);
    });
    let _ = std::panic::take_hook();
    assert!(outcome.is_err());
}

// Code 16.11.6
fn as_they_arrive() {
    let results: Vec<(&str, u16, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // a max-heap pops the slowest kept time first
    let mut podium: BinaryHeap<(u16, &str)> = BinaryHeap::new();
    for (name, time, _) in &results {
        podium.push((*time, *name));
        if podium.len() > 3 {
            podium.pop();
        }
    }
    println!("podium, slowest first:");
    let mut turn: u8 = 0;
    while let Some((time, name)) = podium.pop() {
        println!("    turn {turn}: {name} ({time} s)");
        turn += 1;
    }

    // Takeaway 3: the heap held three runners
    assert_eq!(turn, 3);
    // Watch out: Reverse turns it into a min-heap that keeps the slowest
    let mut wrong_way = BinaryHeap::new();
    for runner in &results {
        wrong_way.push(Reverse(runner.1));
        if wrong_way.len() > 3 {
            wrong_way.pop();
        }
    }
    let kept = wrong_way.into_sorted_vec();
    assert_eq!(kept, [Reverse(3012), Reverse(3012), Reverse(2899)]);
}

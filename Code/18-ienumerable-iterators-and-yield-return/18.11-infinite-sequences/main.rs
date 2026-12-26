// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.11.2
use std::iter;

fn main() {
    let months = ["Jan", "Feb", "Mar"];

    // zip stops at the shorter side
    for (number, month) in (1001..).zip(months) {
        println!("    statement {number}: {month}");
    }

    // Takeaway 1: zip asks the range first, so 1004 is made and dropped
    let mut produced = 0;
    let numbered: Vec<(i32, &str)> =
        (1001..).inspect(|_| produced += 1).zip(months).collect();
    assert_eq!(numbered.len(), 3);
    assert_eq!(produced, 4);
    // Takeaway 1: with the finite side first, the range makes exactly three
    let mut produced_second = 0;
    let numbered_second: Vec<(&str, i32)> = months
        .into_iter()
        .zip((1001..).inspect(|_| produced_second += 1))
        .collect();
    assert_eq!(numbered_second.len(), 3);
    assert_eq!(produced_second, 3);
    // Watch out: an endless iterator reports no upper bound, take gives one
    assert_eq!((1001..).size_hint(), (usize::MAX, None));
    assert_eq!((1001..).take(3).size_hint(), (3, Some(3)));
    // Watch out: an open range of u8 panics in a debug build past 255
    let five: Vec<u8> = (250u8..).take(5).collect();
    assert_eq!(five, [250, 251, 252, 253, 254]);
    std::panic::set_hook(Box::new(|_| {}));
    let overflow = std::panic::catch_unwind(|| (250u8..).take(6).count());
    let _ = std::panic::take_hook();
    assert!(overflow.is_err());
    assert_eq!((250u8..=255).count(), 6);
    // Takeaway 4: take_while stops an endless sequence on a condition
    let goals: Vec<u32> = iter::successors(Some(50), |goal| Some(goal * 2))
        .take_while(|goal| *goal <= 1000)
        .collect();
    assert_eq!(goals, [50, 100, 200, 400, 800]);

    repeat_and_cycle();
}

// Code 18.11.4
fn repeat_and_cycle() {
    // repeat never ends, take supplies the count
    let standing_order: Vec<i32> = iter::repeat(-25).take(4).collect();
    println!("standing order: {standing_order:?}");
    println!("total: {}", standing_order.iter().sum::<i32>());

    // cycle starts the list again each time it runs out
    let pay_days: Vec<u8> = [1, 15].into_iter().cycle().take(5).collect();
    println!("payment days: {pay_days:?}");

    // Takeaway 2: repeat_n is repeat plus take
    assert_eq!(iter::repeat_n(-25, 4).collect::<Vec<i32>>(), standing_order);
    // Watch out: cycle on an empty list ends at once
    let nothing: [u8; 0] = [];
    assert_eq!(nothing.into_iter().cycle().next(), None);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.3.2
fn main() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let members = ["John Smith", "Mary", "Sam"];
    let sam: Vec<u32> = Vec::new();

    println!("days logged: {}", steps.len());
    println!("members: {}", members.len());
    if sam.is_empty() {
        println!("Sam has no steps yet");
    } else {
        println!("Sam has {} days", sam.len());
    }

    let goal_days: u8 = 7;
    if steps.len() == usize::from(goal_days) {
        println!("a full week");
    }

    // Takeaway 2: is_empty is the same test as len() == 0
    assert_eq!(sam.is_empty(), sam.len() == 0);
    // Watch out: len() - 1 on an empty list overflows; checked_sub says None
    assert_eq!(sam.len().checked_sub(1), None);
    std::panic::set_hook(Box::new(|_| {}));
    let below_zero = std::panic::catch_unwind(|| sam.len() - 1);
    let _ = std::panic::take_hook();
    assert!(below_zero.is_err());

    read_by_index();
}

// Code 11.3.4
fn read_by_index() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    println!("day 3: {}", steps[3]);
    for day in [6, 10] {
        match steps.get(day) {
            Some(count) => println!("    day {day}: {count}"),
            None => println!("    day {day}: no such day"),
        }
    }
    let day_ten = steps.get(10).copied().unwrap_or(0);
    println!("day 10 or zero: {day_ten}");

    // Takeaway 4: get gives a reference to the item, or None
    assert_eq!(steps.get(6), Some(&9800));
    assert_eq!(steps.get(10), None);
    // Watch out: an i32 index must be converted to a usize
    let wanted: i32 = 3;
    assert_eq!(steps[wanted as usize], 12000);
    let negative: i32 = -1;
    assert!(usize::try_from(negative).is_err());
    // Watch out: an index past the end panics
    std::panic::set_hook(Box::new(|_| {}));
    let past_end = std::panic::catch_unwind(|| steps[10]);
    let _ = std::panic::take_hook();
    assert!(past_end.is_err());
}

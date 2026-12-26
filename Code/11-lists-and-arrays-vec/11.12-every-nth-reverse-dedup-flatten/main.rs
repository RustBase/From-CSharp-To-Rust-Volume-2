// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.12.2
fn main() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // every second day: Monday, Wednesday, Friday, Sunday
    let mut every_other: Vec<u32> = Vec::new();
    for day in steps.iter().step_by(2) {
        every_other.push(*day);
    }
    println!("every other day: {every_other:?}");
    // every second day from Tuesday: step over a slice that starts there
    let mut from_tuesday: Vec<u32> = Vec::new();
    for day in steps[1..].iter().step_by(2) {
        from_tuesday.push(*day);
    }
    println!("from Tuesday: {from_tuesday:?}");

    // Takeaway 2: stepping over the indexes gives the same days
    let mut by_index: Vec<u32> = Vec::new();
    for index in (0..steps.len()).step_by(2) {
        by_index.push(steps[index]);
    }
    assert_eq!(by_index, every_other);
    // Watch out: step_by starts with the first item
    assert_eq!(every_other[0], steps[0]);
    assert_eq!(from_tuesday[0], steps[1]);
    // Watch out: step_by(0) panics
    std::panic::set_hook(Box::new(|_| {}));
    let zero_step = std::panic::catch_unwind(|| steps.iter().step_by(0).count());
    let _ = std::panic::take_hook();
    assert!(zero_step.is_err());

    reverse();
    remove_duplicates();
    flatten();
}

// Code 11.12.4
fn reverse() {
    let mut steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // walk backward with rev(); the list does not change
    let mut newest_first: Vec<u32> = Vec::new();
    for day in steps.iter().rev() {
        newest_first.push(*day);
    }
    println!("newest first: {newest_first:?}");
    println!("still in order: {steps:?}");
    // turn the list itself around
    steps.reverse();
    println!("after reverse: {steps:?}");

    // Takeaway 4: reverse on a slice turns part of the list around
    let mut weekend_swapped: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    weekend_swapped[5..].reverse();
    assert_eq!(weekend_swapped[5..], [9800, 7700]);
    assert_eq!(newest_first, steps);
}

// Code 11.12.6
fn remove_duplicates() {
    let synced: Vec<u32> = vec![4200, 4200, 8100, 6500, 6500, 6500, 12000];

    // dedup works in place, so it runs on a copy
    let mut cleaned = synced.clone();
    cleaned.dedup();
    println!("cleaned: {cleaned:?}");
    println!("removed: {}", synced.len() - cleaned.len());

    // Watch out: dedup leaves repeats that are not next to each other
    let mut scattered: Vec<u32> = vec![4200, 8100, 4200];
    scattered.dedup();
    assert_eq!(scattered, [4200, 8100, 4200]);
    // sort first, then dedup
    scattered.sort();
    scattered.dedup();
    assert_eq!(scattered, [4200, 8100]);
}

// Code 11.12.8
fn flatten() {
    let weeks: Vec<Vec<u32>> = vec![vec![4200, 8100], vec![6500, 12000, 3900]];

    // concat copies the inner lists, in order, into one new list
    let days = weeks.concat();
    println!("days: {days:?}");
    println!("count: {}", days.len());

    // Takeaway 6: the weeks are still there
    assert_eq!(weeks.len(), 2);
    assert_eq!(weeks[1].len(), 3);
    // Watch out: concat removes one level only
    let months: Vec<Vec<Vec<u32>>> = vec![weeks.clone(), weeks.clone()];
    assert_eq!(months.concat().len(), 4);
    assert_eq!(months.concat().concat().len(), 10);
}

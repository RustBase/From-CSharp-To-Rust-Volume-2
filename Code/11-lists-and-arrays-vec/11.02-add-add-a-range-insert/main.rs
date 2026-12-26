// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.2.2
fn main() {
    let mut steps: Vec<u32> = vec![8100, 6500, 12000, 3900, 7700];

    steps.push(9800);
    println!("Sunday added: {steps:?}");
    steps.insert(0, 4200);
    println!("Monday inserted: {steps:?}");
    let next_week = [5300, 7100];
    steps.extend(next_week);
    println!("next week appended: {steps:?}");
    println!("days: {}", steps.len());

    // Takeaway 2: extend_from_slice gives the same list from a borrowed slice
    let mut from_slice: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900];
    from_slice.extend_from_slice(&[7700, 9800]);
    from_slice.extend_from_slice(&next_week);
    assert_eq!(from_slice, steps);
    // Takeaway 3: extend takes a range too
    let mut day_numbers: Vec<u32> = Vec::new();
    day_numbers.extend(1..=7);
    assert_eq!(day_numbers, vec![1, 2, 3, 4, 5, 6, 7]);
    // Takeaway 4: insert at the length appends, like push
    let mut short: Vec<u32> = vec![5000];
    short.insert(short.len(), 6000);
    assert_eq!(short, vec![5000, 6000]);
    // Watch out: copy the number out instead of holding a reference
    let first = steps[0];
    steps.push(6200);
    assert_eq!(first, 4200);
    // Watch out: insert past the end panics
    std::panic::set_hook(Box::new(|_| {}));
    let past_end = std::panic::catch_unwind(|| {
        let mut one: Vec<u32> = vec![5000];
        one.insert(5, 6000);
    });
    let _ = std::panic::take_hook();
    assert!(past_end.is_err());
    // Watch out: extend with a Vec by value moves it; &other copies the items
    let mut club: Vec<u32> = vec![4200];
    let more: Vec<u32> = vec![8100, 6500];
    club.extend(&more);
    assert_eq!(more.len(), 2);
    club.extend(more);
    assert_eq!(club, vec![4200, 8100, 6500, 8100, 6500]);
}

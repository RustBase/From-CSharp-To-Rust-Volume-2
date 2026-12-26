// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.6.2
fn main() {
    let mut steps: Vec<u32> = vec![
        1000, 1200, 4200, 8100, 6500, 99999, 12000, 3900, 7700, 9800,
    ];

    let mistake = steps.remove(5);
    println!("removed mistaken day: {mistake}");
    let mut test_run = Vec::new();
    test_run.extend(steps.drain(0..2));
    println!("removed test run: {test_run:?}");
    println!("week: {steps:?}");

    // Watch out: RemoveRange(2, 3) is drain(2..5)
    let mut trimmed = steps.clone();
    trimmed.drain(2..2 + 3);
    assert_eq!(trimmed, vec![4200, 8100, 7700, 9800]);
    // Watch out: swap_remove moves the last item into the gap
    let mut unordered = steps.clone();
    assert_eq!(unordered.swap_remove(1), 8100);
    assert_eq!(unordered, vec![4200, 9800, 6500, 12000, 3900, 7700]);
    // Watch out: remove takes an index, so remove(3900) panics
    std::panic::set_hook(Box::new(|_| {}));
    let by_value = std::panic::catch_unwind(|| {
        let mut week = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
        week.remove(3900)
    });
    let _ = std::panic::take_hook();
    assert!(by_value.is_err());

    remove_by_condition();
    replace_a_range();
    truncate_and_split();
}

// Code 11.6.4
fn remove_by_condition() {
    let mut active: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let before = active.len();
    active.retain(|day| *day >= 5000);
    println!("active days: {active:?}");
    println!("dropped {} rest days", before - active.len());

    // Watch out: retain keeps, so the RemoveAll condition must be flipped
    let mut flipped: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    flipped.retain(|day| *day < 5000);
    assert_eq!(flipped, vec![4200, 3900]);
    // Takeaway 3: |&day| reads the number out of the reference too
    let mut by_pattern: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900];
    by_pattern.retain(|&day| day >= 5000);
    assert_eq!(by_pattern, vec![8100, 6500, 12000]);
}

// Code 11.6.6
fn replace_a_range() {
    let mut recorded: Vec<u32> = vec![4200, 8100, 0, 0, 3900, 7700, 9800];
    println!("recorded: {recorded:?}");
    recorded.splice(2..4, [6500, 12000]);
    println!("corrected: {recorded:?}");

    // Takeaway 5: splice hands back the removed items
    let mut again: Vec<u32> = vec![4200, 8100, 0, 0, 3900, 7700, 9800];
    let mut removed = Vec::new();
    removed.extend(again.splice(2..4, [6500, 12000]));
    assert_eq!(removed, vec![0, 0]);
    assert_eq!(again, recorded);
    // Takeaway 5: the new run may be longer than the old one
    let mut longer: Vec<u32> = vec![4200, 8100, 0, 0, 3900];
    longer.splice(2..4, [6500, 12000, 5000]);
    assert_eq!(longer, vec![4200, 8100, 6500, 12000, 5000, 3900]);
    // Watch out: an empty range 2..2 removes nothing and inserts
    let mut inserted: Vec<u32> = vec![4200, 3900];
    inserted.splice(2..2, [7700]);
    assert_eq!(inserted, vec![4200, 3900, 7700]);
}

// Code 11.6.8
fn truncate_and_split() {
    let mut week: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let weekend = week.split_off(5);
    println!("working week: {week:?}");
    println!("weekend: {weekend:?}");
    week.truncate(3);
    println!("first three: {week:?}");
    week.clear();
    println!("after clear: {} days", week.len());

    // Watch out: clear keeps the memory
    assert!(week.capacity() >= 7);
    // Watch out: truncate past the end does nothing
    let mut two: Vec<u32> = vec![4200, 8100];
    two.truncate(10);
    assert_eq!(two, vec![4200, 8100]);
    // Watch out: split_off past the end panics
    std::panic::set_hook(Box::new(|_| {}));
    let past_end = std::panic::catch_unwind(|| {
        let mut short: Vec<u32> = vec![4200, 8100];
        short.split_off(3)
    });
    let _ = std::panic::take_hook();
    assert!(past_end.is_err());
}

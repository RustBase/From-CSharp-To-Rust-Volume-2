// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.13.2
fn main() {
    let fortnight: Vec<u32> = vec![
        4200, 8100, 6500, 12000, 3900, 7700, 9800,
        5100, 7300, 6800, 11000, 4500, 8200, 9900,
    ];

    for (index, week) in fortnight.chunks(7).enumerate() {
        println!("    week {index}: {week:?}");
    }

    // ten days logged so far: a full week, then three days
    let logged = &fortnight[..10];
    for (index, week) in logged.chunks(7).enumerate() {
        println!("    part {index}: {} days", week.len());
    }

    // Takeaway 3: chunks_exact keeps the short tail aside
    let full_weeks = logged.chunks_exact(7);
    assert_eq!(full_weeks.remainder(), [5100, 7300, 6800]);
    assert_eq!(full_weeks.count(), 1);
    // Takeaway 4: to_vec copies a chunk
    let first_week: Vec<u32> = fortnight[..7].to_vec();
    assert_eq!(fortnight.chunks(7).next(), Some(&first_week[..]));
    // Watch out: chunks(0) panics
    std::panic::set_hook(Box::new(|_| {}));
    let zero = std::panic::catch_unwind(|| fortnight.chunks(0).count());
    let _ = std::panic::take_hook();
    assert!(zero.is_err());

    sliding_windows();
}

// Code 11.13.4
fn sliding_windows() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // each day with the next one
    for (index, pair) in steps.windows(2).enumerate() {
        let change = i64::from(pair[1]) - i64::from(pair[0]);
        println!("    change {index}: {} -> {}: {change}", pair[0], pair[1]);
    }
    // every run of three days, and its total
    for (start, window) in steps.windows(3).enumerate() {
        let total = window[0] + window[1] + window[2];
        println!("    days {start} to {}: {total}", start + 2);
    }

    // Takeaway 5: seven days give six pairs and five runs of three
    assert_eq!(steps.windows(2).count(), 6);
    assert_eq!(steps.windows(3).count(), 5);
    // Watch out: u32 subtraction below zero has no u32 answer
    assert_eq!(6500u32.checked_sub(8100), None);
    // Watch out: a window wider than the list gives no windows
    assert_eq!(steps.windows(8).count(), 0);
    // Watch out: windows overlap, chunks do not
    assert_eq!(steps.chunks(3).count(), 3);
    // Watch out: windows(0) panics
    std::panic::set_hook(Box::new(|_| {}));
    let zero = std::panic::catch_unwind(|| steps.windows(0).count());
    let _ = std::panic::take_hook();
    assert!(zero.is_err());
}

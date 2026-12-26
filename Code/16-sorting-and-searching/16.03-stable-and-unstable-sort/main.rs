// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.3.2
fn main() {
    let results: Vec<(&str, u32, u8)> = vec![
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // sort is stable: John Smith stays ahead of Sam
    let mut by_time = results.clone();
    by_time.sort_by_key(|runner| runner.1);
    println!("by time:");
    for (index, (name, time, _)) in by_time.iter().enumerate() {
        println!("    {index}: {name} {time}");
    }
    // sort by age first; the sort by time keeps that order for the tie
    let mut by_age = results.clone();
    by_age.sort_by_key(|runner| runner.2);
    by_age.sort_by_key(|runner| runner.1);
    println!("tie after an age sort: {}, {}", by_age[3].0, by_age[4].0);

    // Takeaway 2: the two passes equal one sort by the tuple key (time, age)
    let mut tuple_key = results.clone();
    tuple_key.sort_by_key(|runner| (runner.1, runner.2));
    assert_eq!(tuple_key, by_age);
    // Takeaway 4: sort_unstable_by_key sorts by time with the same runners
    let mut unstable = results.clone();
    unstable.sort_unstable_by_key(|runner| runner.1);
    assert!(unstable.is_sorted_by_key(|runner| runner.1));
    let mut unstable_settled = unstable.clone();
    unstable_settled.sort();
    let mut stable_settled = by_time.clone();
    stable_settled.sort();
    assert_eq!(unstable_settled, stable_settled);
    // Watch out: on whole tuples, sort_unstable gives the same list as sort
    let mut whole_unstable = results.clone();
    whole_unstable.sort_unstable();
    let mut whole_stable = results.clone();
    whole_stable.sort();
    assert_eq!(whole_unstable, whole_stable);
    // Watch out: 40 entries in 3 waves, sort_unstable moves ties on this run
    let mut entries: Vec<(u8, u8)> = Vec::new();
    for bib in 0..40 {
        entries.push((bib % 3, bib));
    }
    let mut stable_entries = entries.clone();
    stable_entries.sort_by_key(|entry| entry.0);
    let mut unstable_entries = entries.clone();
    unstable_entries.sort_unstable_by_key(|entry| entry.0);
    assert!(unstable_entries.is_sorted_by_key(|entry| entry.0));
    assert_ne!(unstable_entries, stable_entries);
    assert_eq!(stable_entries[0], (0, 0));
    assert_eq!(stable_entries[1], (0, 3));

    unstable_sort();
}

// Code 16.3.4
fn unstable_sort() {
    let mut times: Vec<u32> = vec![3012, 2655, 3012, 2710, 2899];

    // two equal numbers cannot be told apart, so stability buys nothing
    times.sort_unstable();
    println!("times: {times:?}");

    // Takeaway 3: the same list as the stable sort
    let mut stable: Vec<u32> = vec![3012, 2655, 3012, 2710, 2899];
    stable.sort();
    assert_eq!(times, stable);
}

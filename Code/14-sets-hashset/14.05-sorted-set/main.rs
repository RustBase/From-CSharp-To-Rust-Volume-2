// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.5.2
use std::collections::{BTreeSet, HashSet};

fn main() {
    let sign_ups: [u16; 4] = [301, 105, 210, 105];

    let courses = BTreeSet::from(sign_ups);
    println!("{} sign-ups, {} courses", sign_ups.len(), courses.len());
    // the tree walks its values in order, with no sort step
    for (index, code) in courses.iter().enumerate() {
        println!("    course {index}: {code}");
    }
    if let (Some(lowest), Some(highest)) = (courses.first(), courses.last()) {
        println!("lowest: {lowest}, highest: {highest}");
    }
    // range leaves out its upper end, so 300 is not asked for
    for (index, code) in courses.range(200..300).enumerate() {
        println!("    in the 200s {index}: {code}");
    }

    // Takeaway 2: the ends of an empty set are None
    let empty: BTreeSet<u16> = BTreeSet::new();
    assert_eq!(empty.first(), None);
    assert_eq!(empty.last(), None);
    // Takeaway 3: 200..=299 asks for the same codes as 200..300
    let mut inclusive = Vec::new();
    for code in courses.range(200..=299) {
        inclusive.push(*code);
    }
    assert_eq!(inclusive, [210]);
    // Takeaway 4: insert, contains and remove work as on a HashSet
    let mut more = courses.clone();
    assert!(!more.insert(105));
    assert!(more.insert(250));
    assert!(more.contains(&250));
    assert!(more.remove(&301));
    let mut walked = Vec::new();
    for code in &more {
        walked.push(*code);
    }
    assert_eq!(walked, [105, 210, 250]);
    // Takeaway 5: a HashSet gives the same order only after a sort
    let unsorted = HashSet::from(sign_ups);
    let mut sorted = Vec::new();
    for code in &unsorted {
        sorted.push(*code);
    }
    sorted.sort();
    assert_eq!(sorted, [105, 210, 301]);
    // Watch out: 200..301 leaves out 301, 200..=301 takes it in
    assert_eq!(courses.range(200..301).count(), 1);
    assert_eq!(courses.range(200..=301).count(), 2);
    // Watch out: a range with its bounds the wrong way round panics
    std::panic::set_hook(Box::new(|_| {}));
    let reversed = std::panic::catch_unwind(|| courses.range(300..200).count());
    let _ = std::panic::take_hook();
    assert!(reversed.is_err());
}

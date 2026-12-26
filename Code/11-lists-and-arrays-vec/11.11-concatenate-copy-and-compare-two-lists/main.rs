// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.11.2
fn main() {
    let mut week: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900];
    let weekend: Vec<u32> = vec![7700, 9800];

    // extend borrows the weekend and copies its days onto the end
    week.extend(&weekend);
    println!("week: {week:?}");
    println!("weekend still has {} days", weekend.len());

    // Takeaway 2: extend_from_slice does the same for a slice
    let mut again: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900];
    again.extend_from_slice(&weekend);
    assert_eq!(again, week);
    // Watch out: extend with the Vec itself moves it in
    let spare = weekend.clone();
    let mut moved_in: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900];
    moved_in.extend(spare);
    assert_eq!(moved_in, week);

    copy_a_list();
    compare_two_lists();
}

// Code 11.11.4
fn copy_a_list() {
    let members: Vec<String> = vec![
        String::from("John Smith"),
        String::from("Mary"),
        String::from("Sam"),
    ];

    let mut relay = members.clone();
    // Sam sits this one out, and Mary is captain
    relay.remove(2);
    relay[1].push_str(" (captain)");
    println!("members: {}", members.join(", "));
    println!("relay: {}", relay.join(", "));

    // a move: nothing is copied, and members is gone
    let roster = members;
    println!("roster: {} names", roster.len());

    // Takeaway 4: to_vec copies a slice, part of a list or all of it
    assert_eq!(roster[..2].to_vec(), ["John Smith", "Mary"]);
    assert_eq!(roster.to_vec(), roster);
    // Watch out: a fixed array of numbers copies on assignment
    let days: [u32; 2] = [4200, 8100];
    let mut copy = days;
    copy[0] = 0;
    assert_eq!(copy[0], 0);
    assert_eq!(days[0], 4200);
}

// Code 11.11.6
fn compare_two_lists() {
    let phone: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let watch: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let sam: Vec<u32> = vec![4200, 8100, 7000, 12000, 3900, 7700, 9800];

    let agree = phone == watch;
    println!("phone and watch agree: {}", if agree { "yes" } else { "no" });
    let same = phone == sam;
    println!("Mary and Sam agree: {}", if same { "yes" } else { "no" });
    // element by element, until the first difference
    let before = phone < sam;
    println!("Mary comes before Sam: {}", if before { "yes" } else { "no" });

    // Takeaway 7: a Vec compares with an array, and slices compare too
    let synced = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    assert!(phone == synced);
    assert!(phone[..2] == sam[..2]);
    // Takeaway 8: cmp gives the whole answer
    assert_eq!(phone.cmp(&sam), std::cmp::Ordering::Less);
    assert_eq!(phone.cmp(&watch), std::cmp::Ordering::Equal);
    // Watch out: a shorter prefix comes first
    let two_days: Vec<u32> = vec![4200, 8100];
    assert!(two_days < phone);
    // Watch out: lists of f64 have == and <, but not cmp
    let morning: Vec<f64> = vec![1.5, 2.0];
    let evening: Vec<f64> = vec![1.5, 2.5];
    assert!(morning != evening && morning < evening);
}

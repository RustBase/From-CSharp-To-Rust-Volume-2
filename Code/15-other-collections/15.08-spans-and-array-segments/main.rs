// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.8.2
fn total(bays: &[u32]) -> u32 {
    let mut sum = 0;
    for count in bays {
        sum += count;
    }
    sum
}

fn main() {
    let counts: [u32; 12] = [5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];
    // aisle B is counts 4 to 7: a view, no copy
    let aisle_b = &counts[4..8];
    println!("aisle B: {aisle_b:?}");
    println!("aisle B total: {}", total(aisle_b));
    let aisle_c = &counts[8..12];
    println!("aisle C total: {}", total(aisle_c));
    println!("grid total: {}", total(&counts));

    // Takeaway 1: a slice of a slice still points into counts
    assert_eq!(&counts[4..8][1..3], &[3, 0]);
    assert_eq!(total(&counts[4..8][1..3]), 3);
    // Watch out: a range past the end panics, get returns None
    assert_eq!(counts.get(10..14), None);
    assert_eq!(counts.get(8..12), Some(&[6, 2, 8, 0][..]));
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(|| {
        let end = counts.len() + 2;
        total(&counts[10..end])
    });
    let _ = std::panic::take_hook();
    assert!(caught.is_err());

    write_through_a_view();
    two_writable_halves();
}

// Code 15.8.4
fn restock(bays: &mut [u32], amount: u32) {
    for count in bays {
        if *count == 0 {
            *count = amount;
        }
    }
}

fn write_through_a_view() {
    let mut counts: [u32; 12] = [5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];
    // writes through the slice land in the array
    restock(&mut counts[4..8], 5);
    println!("grid: {counts:?}");

    // Takeaway 2: only aisle B changed, bay 1 of aisle A is still 0
    assert_eq!(counts[1], 0);
    assert_eq!(counts[6], 5);
}

// Code 15.8.6
fn two_writable_halves() {
    let mut counts: [u32; 12] = [5, 0, 2, 7, 1, 3, 5, 4, 6, 2, 8, 0];
    // two halves of aisle B that do not overlap
    let (front, back) = counts[4..8].split_at_mut(2);
    // move two units from the back half to the front half
    back[0] -= 2;
    front[0] += 2;
    println!("front half: {front:?}");
    println!("back half: {back:?}");
    println!("grid: {counts:?}");

    // Takeaway 3: split_at is the read-only form
    let (left, right) = counts[8..12].split_at(2);
    assert_eq!((total(left), total(right)), (8, 8));
}

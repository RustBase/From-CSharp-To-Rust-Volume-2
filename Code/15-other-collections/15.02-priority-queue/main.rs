// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.2.2
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut jobs: BinaryHeap<(Reverse<u8>, &str)> = BinaryHeap::new();
    jobs.push((Reverse(3), "restock"));
    jobs.push((Reverse(1), "repair forklift"));
    jobs.push((Reverse(2), "ship order 17"));

    // peek looks at the most urgent job and leaves it in the heap
    if let Some((Reverse(urgency), job)) = jobs.peek() {
        println!("next job: {job} ({urgency})");
    }
    println!("most urgent first:");
    let mut turn: u8 = 0;
    while let Some((Reverse(urgency), job)) = jobs.pop() {
        println!("    turn {turn}: {job} ({urgency})");
        turn += 1;
    }

    // Takeaway 1: Reverse flips the comparison, so Reverse(1) is the larger
    assert!(Reverse(1) > Reverse(3));
    // Takeaway 2: peek leaves the job in the heap
    let heap = BinaryHeap::from([(Reverse(3), "restock"), (Reverse(1), "repair")]);
    assert_eq!(heap.peek(), Some(&(Reverse(1), "repair")));
    assert_eq!(heap.len(), 2);
    // Takeaway 4: an empty heap answers None
    assert_eq!(jobs.pop(), None);
    assert_eq!(jobs.peek(), None);
    assert_eq!(turn, 3);

    // Watch out: equal urgencies fall through to the name, Z to A
    let mut ties = BinaryHeap::new();
    ties.push((Reverse(2), "restock"));
    ties.push((Reverse(2), "ship order 17"));
    ties.push((Reverse(2), "count stock"));
    assert_eq!(ties.pop(), Some((Reverse(2), "ship order 17")));
    assert_eq!(ties.pop(), Some((Reverse(2), "restock")));
    assert_eq!(ties.pop(), Some((Reverse(2), "count stock")));
    // Watch out: a sequence number keeps arrival order
    let mut ties = BinaryHeap::new();
    ties.push(Reverse((2, 0, "restock")));
    ties.push(Reverse((2, 1, "ship order 17")));
    ties.push(Reverse((2, 2, "count stock")));
    assert_eq!(ties.pop(), Some(Reverse((2, 0, "restock"))));
    assert_eq!(ties.pop(), Some(Reverse((2, 1, "ship order 17"))));
    assert_eq!(ties.pop(), Some(Reverse((2, 2, "count stock"))));

    // Watch out: into_sorted_vec gives every job in ascending order
    let all = BinaryHeap::from([(3, "restock"), (1, "repair"), (2, "ship")]);
    assert_eq!(all.into_sorted_vec(), [(1, "repair"), (2, "ship"), (3, "restock")]);

    largest_first();
}

// Code 15.2.4
fn largest_first() {
    let mut jobs: BinaryHeap<(u8, &str)> = BinaryHeap::new();
    jobs.push((3, "restock"));
    jobs.push((1, "repair forklift"));
    jobs.push((2, "ship order 17"));

    println!("least urgent first:");
    let mut turn: u8 = 0;
    while let Some((urgency, job)) = jobs.pop() {
        println!("    turn {turn}: {job} ({urgency})");
        turn += 1;
    }

    // Takeaway 3 and Watch out: without Reverse the largest comes first
    let mut wrong = BinaryHeap::from([(3, "restock"), (1, "repair forklift")]);
    assert_eq!(wrong.pop(), Some((3, "restock")));
    assert_eq!(turn, 3);
}

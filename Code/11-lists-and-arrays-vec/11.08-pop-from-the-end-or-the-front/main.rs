// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.8.2
fn main() {
    let mut steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // pop takes the last day off and hands it back in an Option
    if let Some(last) = steps.pop() {
        println!("popped: {last}");
    }
    // remove(0) takes the first day off; the rest shift down by one
    let first = steps.remove(0);
    println!("removed first: {first}");
    println!("left: {steps:?}");

    let mut undo: u8 = 0;
    while let Some(day) = steps.pop() {
        println!("    undo {undo}: {day}");
        undo += 1;
    }
    if steps.pop().is_none() {
        println!("nothing left to pop");
    }

    // Takeaway 1: pop gave Some(9800) and shortened the list
    let mut week: Vec<u32> = vec![4200, 8100];
    assert_eq!(week.last(), Some(&8100));
    assert_eq!(week.len(), 2);
    assert_eq!(week.pop(), Some(8100));
    assert_eq!(week.len(), 1);
    // Takeaway 3: pop on an empty list is None
    assert_eq!(steps.pop(), None);
    assert_eq!(undo, 5);

    // Watch out: remove(0) on an empty list and pop().unwrap() both panic
    std::panic::set_hook(Box::new(|_| {}));
    let remove_panics = std::panic::catch_unwind(|| {
        let mut empty: Vec<u32> = Vec::new();
        empty.remove(0)
    })
    .is_err();
    let unwrap_panics = std::panic::catch_unwind(|| {
        let mut empty: Vec<u32> = Vec::new();
        empty.pop().unwrap()
    })
    .is_err();
    let _ = std::panic::take_hook();
    assert!(remove_panics);
    assert!(unwrap_panics);

    both_ends();
}

// Code 11.8.4
use std::collections::VecDeque;

fn both_ends() {
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("Mary");
    queue.push_back("Sam");
    // a booking puts John Smith at the front
    queue.push_front("John Smith");
    println!("waiting: {}", queue.make_contiguous().join(", "));

    if let Some(next) = queue.pop_front() {
        println!("on the treadmill: {next}");
    }
    if let Some(gave_up) = queue.pop_back() {
        println!("gave up waiting: {gave_up}");
    }
    println!("waiting: {}", queue.make_contiguous().join(", "));

    // Takeaway 5: front and back look without removing; indexing works
    let line: VecDeque<&str> = VecDeque::from(["John Smith", "Mary", "Sam"]);
    assert_eq!(line.front(), Some(&"John Smith"));
    assert_eq!(line.back(), Some(&"Sam"));
    assert_eq!(line[1], "Mary");
    assert_eq!(line.len(), 3);

    // Takeaway 7: after make_contiguous the items are one slice
    let mut ring: VecDeque<&str> = VecDeque::new();
    ring.push_back("Mary");
    ring.push_front("John Smith");
    assert_eq!(ring.make_contiguous().len(), 2);
    assert!(ring.as_slices().1.is_empty());

    // Takeaway 6: push_back and pop_front make a first-in, first-out queue
    let mut fifo: VecDeque<&str> = VecDeque::from(["John Smith", "Mary"]);
    assert_eq!(fifo.pop_front(), Some("John Smith"));
    assert_eq!(fifo.pop_front(), Some("Mary"));
    // Watch out: an empty deque answers None
    assert_eq!(fifo.pop_front(), None);
    assert_eq!(fifo.pop_back(), None);
}

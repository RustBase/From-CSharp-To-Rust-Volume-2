// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.1.2
fn main() {
    let mut dock: Vec<&str> = Vec::new();
    dock.push("P1");
    dock.push("P2");
    dock.push("P3");
    println!("pallets on the dock: {}", dock.len());

    // last looks at the top pallet and leaves it on the stack
    if let Some(top) = dock.last() {
        println!("top pallet: {top}");
    }
    let mut unload: u8 = 0;
    while let Some(pallet) = dock.pop() {
        println!("    unload {unload}: {pallet}");
        unload += 1;
    }
    if dock.pop().is_none() {
        println!("dock empty: nothing to unload");
    }

    // Takeaway 1: pop gives the top first, then None
    let mut pallets = vec!["P1", "P2", "P3"];
    assert_eq!(pallets.pop(), Some("P3"));
    assert_eq!(pallets.pop(), Some("P2"));
    assert_eq!(pallets.pop(), Some("P1"));
    assert_eq!(pallets.pop(), None);
    assert_eq!(unload, 3);
    // Takeaway 2: last looks without removing
    let pallets = vec!["P1", "P2", "P3"];
    assert_eq!(pallets.last(), Some(&"P3"));
    assert_eq!(pallets.len(), 3);
    // Takeaway 4: an empty stack answers None
    assert_eq!(dock.last(), None);

    // Watch out: a Vec lists bottom first; rev() gives the C# order
    assert_eq!(pallets.join(" "), "P1 P2 P3");
    let mut top_first: Vec<&str> = Vec::new();
    for pallet in pallets.iter().rev() {
        top_first.push(pallet);
    }
    assert_eq!(top_first.join(" "), "P3 P2 P1");

    // Watch out: remove(0) works as a queue, and the rest move down
    let mut line = vec!["T-101", "T-102", "T-103"];
    assert_eq!(line.remove(0), "T-101");
    assert_eq!(line, ["T-102", "T-103"]);

    gate();
}

// Code 15.1.4
use std::collections::VecDeque;

fn gate() {
    let mut gate: VecDeque<&str> = VecDeque::new();
    gate.push_back("T-101");
    gate.push_back("T-102");
    gate.push_back("T-103");
    println!("trucks at the gate: {}", gate.len());

    // front looks at the next truck and leaves it in the queue
    if let Some(next) = gate.front() {
        println!("next truck: {next}");
    }
    let mut serve: u8 = 0;
    while let Some(truck) = gate.pop_front() {
        println!("    serve {serve}: {truck}");
        serve += 1;
    }
    if gate.pop_front().is_none() {
        println!("gate empty: no truck waiting");
    }

    // Takeaway 3: pop_front serves in arrival order
    let mut trucks = VecDeque::from(["T-101", "T-102", "T-103"]);
    assert_eq!(trucks.front(), Some(&"T-101"));
    assert_eq!(trucks.pop_front(), Some("T-101"));
    assert_eq!(trucks.pop_front(), Some("T-102"));
    assert_eq!(serve, 3);
    // Takeaway 4: an empty queue answers None
    assert_eq!(gate.front(), None);

    // Takeaway 5: a VecDeque is a stack from the back as well
    let mut both = VecDeque::from(["P1", "P2", "P3"]);
    assert_eq!(both.pop_back(), Some("P3"));
    assert_eq!(both.pop_front(), Some("P1"));
    both.push_front("P0");
    assert_eq!(both.front(), Some(&"P0"));
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.6.2
use std::collections::{LinkedList, VecDeque};

// the stops of a route, joined with arrows
fn route_text(route: &LinkedList<&str>) -> String {
    let mut stops = Vec::new();
    for stop in route {
        stops.push(*stop);
    }
    stops.join(" -> ")
}

fn main() {
    let mut route = LinkedList::from(["A4", "B2"]);
    route.push_front("A1");
    route.push_back("C3");
    println!("route: {}", route_text(&route));
    if let Some(stop) = route.front() {
        println!("first stop: {stop}");
    }
    if let Some(picked) = route.pop_front() {
        println!("after picking {picked}: {}", route_text(&route));
    }
    println!("stops left: {}", route.len());

    // Takeaway 1: back() reads the other end
    assert_eq!(route.back(), Some(&"C3"));
    // Takeaway 2: the ends of an empty list are None
    let mut empty: LinkedList<&str> = LinkedList::new();
    assert_eq!(empty.front(), None);
    assert_eq!(empty.pop_front(), None);

    insert_after_a_stop();

    // Watch out: no index, so the third stop is reached by walking
    let route = LinkedList::from(["A1", "A4", "B1", "B2"]);
    let mut third = None;
    for (index, stop) in route.iter().enumerate() {
        if index == 2 {
            third = Some(*stop);
        }
    }
    assert_eq!(third, Some("B1"));
    // Watch out: split_off at the length gives an empty list, past it panics
    let mut two = LinkedList::from(["A1", "A4"]);
    assert!(two.split_off(2).is_empty());
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(|| {
        let mut short = LinkedList::from(["A1", "A4"]);
        short.split_off(3)
    });
    let _ = std::panic::take_hook();
    assert!(caught.is_err());
    // Watch out: a VecDeque inserts at an index and reads by index
    let mut deque = VecDeque::from(["A1", "A4", "B2", "C3"]);
    deque.insert(2, "B1");
    assert_eq!(deque, ["A1", "A4", "B1", "B2", "C3"]);
    assert_eq!(deque[2], "B1");
}

// Code 15.6.4
fn insert_after_a_stop() {
    let mut route = LinkedList::from(["A1", "A4", "B2", "C3"]);
    // no node to hold: walk the list for the index of A4
    let mut position = None;
    for (index, stop) in route.iter().enumerate() {
        if *stop == "A4" {
            position = Some(index);
        }
    }
    if let Some(index) = position {
        // cut after A4, add B1, then join the back half on again
        let mut tail = route.split_off(index + 1);
        route.push_back("B1");
        route.append(&mut tail);
        assert!(tail.is_empty());
    }
    for (index, stop) in route.iter().enumerate() {
        println!("    stop {index}: {stop}");
    }

    // Takeaway 3: A4 was at index 1
    assert_eq!(position, Some(1));
    // Takeaway 3: a stop that is not on the route has no index
    let mut missing = None;
    for (index, stop) in route.iter().enumerate() {
        if *stop == "Z9" {
            missing = Some(index);
        }
    }
    assert_eq!(missing, None);
}

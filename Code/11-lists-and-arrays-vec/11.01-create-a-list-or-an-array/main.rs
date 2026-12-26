// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.1.2
fn main() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    println!("steps: {steps:?}");
    let members = vec!["John Smith", "Mary", "Sam"];
    println!("members: {}", members.join(", "));

    let mut log: Vec<u32> = Vec::new();
    log.push(4200);
    log.push(8100);
    println!("log: {} days", log.len());

    let mut week = Vec::with_capacity(7);
    println!("week before: {} days", week.len());
    for day in &steps {
        week.push(*day);
    }
    println!("week after: {} days", week.len());

    // Takeaway 1: the loop only borrowed steps, so it is still there
    assert_eq!(steps.len(), 7);
    assert_eq!(week, steps);
    // Takeaway 2: Vec::new() reserves nothing until the first push
    let empty: Vec<u32> = Vec::new();
    assert_eq!(empty.capacity(), 0);
    assert_eq!(log, vec![4200, 8100]);
    // Takeaway 3 and Watch out: with_capacity gives at least 7, and the
    // seven pushes fill room that is already there
    let mut reserved: Vec<u32> = Vec::with_capacity(7);
    let room = reserved.capacity();
    assert!(room >= 7);
    for day in &steps {
        reserved.push(*day);
    }
    assert_eq!(reserved.capacity(), room);

    many_copies();
    fixed_array();
}

// Code 11.1.4
fn many_copies() {
    let mut counters: Vec<u32> = vec![0; 7];
    counters[2] = 6500;
    println!("counters: {counters:?}");

    let members = vec!["John Smith", "Mary", "Sam"];
    let mut notes = vec![String::new(); members.len()];
    notes[1].push_str("new record");
    for index in 0..notes.len() {
        println!("    note {index}: '{}'", notes[index]);
    }

    // Takeaway 4: only Wednesday changed
    assert_eq!(counters, vec![0, 0, 6500, 0, 0, 0, 0]);
    // Takeaway 5 and Watch out: each slot is its own String
    assert_eq!(notes[0], "");
    assert_eq!(notes[2], "");
    // Takeaway 5: the same as pushing one value seven times
    let mut zeros: Vec<u32> = Vec::new();
    for _ in 0..7 {
        zeros.push(0);
    }
    assert_eq!(zeros, vec![0; 7]);
}

// Code 11.1.6
const DAYS: usize = 7;

fn total(days: &[u32]) -> u32 {
    let mut sum = 0;
    for day in days {
        sum += day;
    }
    sum
}

fn fixed_array() {
    let week: [u32; DAYS] = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    println!("week: {} days, {} steps", week.len(), total(&week));
    let mut next_week = [0; DAYS];
    next_week[0] = 5100;
    next_week[1] = 6300;
    println!("next week: {} steps", total(&next_week));
    let log: Vec<u32> = vec![5100, 6300, 7000];
    println!("log: {} steps", total(&log));

    // Takeaway 6: one function took the array, the zeroed array and the Vec
    assert_eq!(total(&week), 52200);
    assert_eq!(total(&next_week), 11400);
    assert_eq!(total(&log), 18400);
    // Watch out: assigning an array copies it
    let mut copy = week;
    copy[0] = 0;
    assert_eq!(week[0], 4200);
    assert_eq!(copy[0], 0);
    // Watch out: to_vec turns an array into a Vec
    let mut grown = week.to_vec();
    grown.push(5000);
    assert_eq!(grown.len(), 8);
}

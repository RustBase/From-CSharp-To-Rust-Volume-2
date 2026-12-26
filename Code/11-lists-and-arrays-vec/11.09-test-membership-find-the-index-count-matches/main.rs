// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.9.2
fn main() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    let has_big_day = steps.contains(&12000);
    println!("12000-step day: {}", if has_big_day { "yes" } else { "no" });

    // position hands each item to the closure as a &u32
    if let Some(index) = steps.iter().position(|&day| day == 12000) {
        println!("first 12000-step day: index {index}");
    }
    if let Some(index) = steps.iter().position(|&day| day > 8000) {
        println!("first day over 8000: index {index}");
    }
    if steps.iter().position(|&day| day == 20000).is_none() {
        println!("20000-step day: none");
    }

    // Takeaway 1: contains answered true
    assert!(has_big_day);
    // Takeaway 2: Some(3) and Some(1)
    assert_eq!(steps.iter().position(|&day| day == 12000), Some(3));
    assert_eq!(steps.iter().position(|&day| day > 8000), Some(1));
    // Takeaway 4: without the & pattern, the closure dereferences
    assert_eq!(steps.iter().position(|day| *day > 8000), Some(1));

    // Watch out: a Vec<String> is searched for a &str with position
    let members: Vec<String> = vec![
        String::from("John Smith"),
        String::from("Mary"),
        String::from("Sam"),
    ];
    assert_eq!(members.iter().position(|name| name == "Mary"), Some(1));
    // Watch out: rposition finds the last match
    let glitch: Vec<u32> = vec![4200, 4200, 8100];
    assert_eq!(glitch.iter().position(|&day| day == 4200), Some(0));
    assert_eq!(glitch.iter().rposition(|&day| day == 4200), Some(1));

    count_matches();
}

// Code 11.9.4
fn count_matches() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // a for loop over &steps reads each day as a &u32
    let mut over: u8 = 0;
    for day in &steps {
        if *day > 8000 {
            over += 1;
        }
    }
    println!("days over 8000: {over}");

    // Takeaway 5: three days passed 8000
    assert_eq!(over, 3);
}

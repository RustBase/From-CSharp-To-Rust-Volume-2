// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.12.2
use std::collections::HashMap;

fn open() {
    println!("    till opened");
}

fn close() {
    println!("    till closed");
}

fn main() {
    let mut commands: HashMap<&str, fn()> = HashMap::new();
    commands.insert("open", open);
    commands.insert("close", close);
    for command in ["open", "refund", "close"] {
        match commands.get(command) {
            Some(handler) => handler(),
            None => println!("    unknown command: {command}"),
        }
    }

    // Watch out: HashMap::from needs the cast to fn() on the first function
    let from_array =
        HashMap::from([("open", open as fn()), ("close", close)]);
    assert_eq!(from_array.len(), 2);
    // Takeaway 4: a closure that captures nothing fits a fn() map
    commands.insert("quiet", || {});
    assert_eq!(commands.len(), 3);
    // Takeaway 5: a match does the same dispatch for a fixed set
    assert_eq!(describe("close"), "known");
    assert_eq!(describe("refund"), "unknown");
    // Watch out: indexing a missing command panics
    std::panic::set_hook(Box::new(|_| {}));
    let missing = std::panic::catch_unwind(|| from_array["refund"]);
    let _ = std::panic::take_hook();
    assert!(missing.is_err());

    closures_that_capture();
}

fn describe(command: &str) -> &str {
    match command {
        "open" | "close" => "known",
        _ => "unknown",
    }
}

// Code 13.12.4
fn closures_that_capture() {
    let till = "Till 2";
    let mut commands: HashMap<&str, Box<dyn Fn()>> = HashMap::new();
    // each closure captures till, so it needs a Box<dyn Fn()>
    commands.insert("open", Box::new(move || println!("    {till} opened")));
    commands.insert("close", Box::new(move || println!("    {till} closed")));
    for command in ["open", "close"] {
        if let Some(handler) = commands.get(command) {
            handler();
        }
    }

    // Takeaway 3: a named function fits a Box<dyn Fn()> map too
    commands.insert("shut", Box::new(close));
    assert_eq!(commands.len(), 3);
}

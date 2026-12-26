// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.5.2
fn main() {
    let names: Vec<&str> = vec!["Mary", "John Smith", "sam", "Kim", "alex"];

    // by code point: every capital letter before every small one
    let mut ordinal = names.clone();
    ordinal.sort();
    println!("ordinal: {}", ordinal.join(", "));

    // Takeaway 1: A to Z are code points 65 to 90, a to z are 97 to 122
    assert_eq!('Z' as u32, 90);
    assert_eq!('a' as u32, 97);
    assert!("Mary" < "alex");
    // Watch out: code point order is not alphabetical for accented letters
    let mut accented: Vec<&str> = vec!["Émile", "eva", "Zoe"];
    accented.sort();
    assert_eq!(accented, ["Zoe", "eva", "Émile"]);

    ignore_case();
}

// Code 16.5.4
fn ignore_case() {
    let names: Vec<&str> = vec!["Mary", "John Smith", "sam", "Kim", "alex"];

    // the key is a lowercase copy of each name
    let mut ignoring_case = names.clone();
    ignoring_case.sort_by_key(|name| name.to_lowercase());
    println!("ignoring case: {}", ignoring_case.join(", "));

    // Takeaway 3: sort_by_cached_key gives the same list
    let mut cached = names.clone();
    cached.sort_by_cached_key(|name| name.to_lowercase());
    assert_eq!(cached, ignoring_case);
    // Watch out: to_lowercase puts _ before letters, to_uppercase after
    let mut handles: Vec<&str> = vec!["Evan", "eva_r"];
    handles.sort_by_key(|handle| handle.to_lowercase());
    assert_eq!(handles, ["eva_r", "Evan"]);
    handles.sort_by_key(|handle| handle.to_uppercase());
    assert_eq!(handles, ["Evan", "eva_r"]);
    // Watch out: ignoring case, a tie keeps its input order
    let mut tie: Vec<&str> = vec!["sam", "Sam"];
    tie.sort_by_key(|name| name.to_lowercase());
    assert_eq!(tie, ["sam", "Sam"]);
    // a tuple key with the name itself settles the tie in ordinal order
    let mut settled: Vec<&str> = vec!["sam", "Sam"];
    settled.sort_by_key(|name| (name.to_lowercase(), *name));
    assert_eq!(settled, ["Sam", "sam"]);
}

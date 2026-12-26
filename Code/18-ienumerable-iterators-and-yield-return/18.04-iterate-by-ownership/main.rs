// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.4.2
fn main() {
    let texts = [
        "refund", "groceries", "bus pass",
        "transfer in", "coffee", "phone bill",
    ];
    let descriptions: Vec<String> =
        texts.into_iter().map(String::from).collect();
    let amounts = [120, -45, -30, 200, -15, -60];

    // into_iter moves each String out of descriptions
    let payments: Vec<String> = descriptions
        .into_iter()
        .zip(amounts)
        .filter(|(_, amount)| *amount < 0)
        .map(|(description, _)| description)
        .collect();
    println!("payments: {}", payments.join(", "));

    // Takeaway 1: the String moved, its text did not
    let again: Vec<String> = texts.into_iter().map(String::from).collect();
    let groceries_text = again[1].as_ptr();
    let moved: Vec<String> = again
        .into_iter()
        .zip(amounts)
        .filter(|(_, amount)| *amount < 0)
        .map(|(description, _)| description)
        .collect();
    assert_eq!(moved[0].as_ptr(), groceries_text);
    assert_eq!(moved, payments);
    let kept: Vec<String> = texts.into_iter().map(String::from).collect();
    // Takeaway 2: refund and transfer in were dropped on the way
    assert_eq!(texts.len() - payments.len(), 2);
    // Takeaway 4: amounts is Copy, so zip took a copy and it is still here
    assert_eq!(amounts.len(), 6);
    // Watch out: iter() and cloned() keep the original, at the price of copies
    let copies: Vec<String> = kept
        .iter()
        .zip(amounts)
        .filter(|(_, amount)| *amount < 0)
        .map(|(description, _)| description.clone())
        .collect();
    assert_eq!(copies, payments);
    assert_eq!(kept.len(), 6);
    assert_ne!(copies[0].as_ptr(), kept[1].as_ptr());
    // Watch out: into_iter on a reference borrows; the items are &String
    let borrowed: Vec<&String> = (&kept).into_iter().collect();
    assert!(std::ptr::eq(borrowed[0], &kept[0]));

    own_each_item();
}

// Code 18.4.4
fn own_each_item() {
    let texts = ["groceries", "bus pass", "coffee", "phone bill"];
    let payments: Vec<String> = texts.into_iter().map(String::from).collect();

    // the loop owns each String, so it may change it in place
    let mut labels = Vec::new();
    for mut description in payments {
        description.make_ascii_uppercase();
        labels.push(description);
    }
    println!("labels: {}", labels.join(", "));

    // Takeaway 3: the label is the same text, changed in place
    let again: Vec<String> = texts.into_iter().map(String::from).collect();
    let first_text = again[0].as_ptr();
    let mut in_place = Vec::new();
    for mut description in again {
        description.make_ascii_uppercase();
        in_place.push(description);
    }
    assert_eq!(in_place[0].as_ptr(), first_text);
    assert_eq!(in_place, labels);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.9.2
use std::num::ParseIntError;

fn main() {
    let column = ["2", "1", "1", "3", "0"];
    let typed = ["2", "x", "3", ""];

    let quantities: Result<Vec<u32>, ParseIntError> =
        column.iter().map(|text| text.parse::<u32>()).collect();
    match &quantities {
        Ok(numbers) => println!("quantities: {numbers:?}"),
        Err(error) => println!("quantities: {error}"),
    }
    let checked: Result<Vec<u32>, String> = typed
        .iter()
        .map(|text| {
            text.parse::<u32>()
                .map_err(|_| format!("bad quantity '{text}'"))
        })
        .collect();
    match checked {
        Ok(numbers) => println!("typed quantities: {}", numbers.len()),
        Err(error) => println!("typed quantities: {error}"),
    }

    // Takeaway 1: Ok of all five numbers
    assert_eq!(quantities, Ok(vec![2, 1, 1, 3, 0]));
    // Takeaway 2: without map_err the error is the standard message
    let plain: Result<Vec<u32>, ParseIntError> =
        typed.iter().map(|text| text.parse::<u32>()).collect();
    assert_eq!(plain.unwrap_err().to_string(), "invalid digit found in string");
    // Takeaway 4: sum collects Results too, and Option works the same way
    let units: Result<u32, ParseIntError> =
        column.iter().map(|text| text.parse::<u32>()).sum();
    assert_eq!(units, Ok(7));
    let all_there: Option<Vec<u32>> =
        column.iter().map(|text| text.parse::<u32>().ok()).collect();
    assert_eq!(all_there, Some(vec![2, 1, 1, 3, 0]));
    let one_missing: Option<Vec<u32>> =
        typed.iter().map(|text| text.parse::<u32>().ok()).collect();
    assert_eq!(one_missing, None);
    // Watch out: collect stops at the first error; "3" and "" are never parsed
    let mut parsed = 0;
    let stopped: Result<Vec<u32>, ParseIntError> = typed
        .iter()
        .map(|text| {
            parsed += 1;
            text.parse::<u32>()
        })
        .collect();
    assert!(stopped.is_err());
    assert_eq!(parsed, 2);
    // Watch out: partition keeps every success and every failure
    let (good, bad): (Vec<_>, Vec<_>) = typed
        .iter()
        .map(|text| text.parse::<u32>())
        .partition(|result| result.is_ok());
    assert_eq!((good.len(), bad.len()), (2, 2));
    // Watch out: parse does not skip spaces
    assert!(" 2 ".parse::<u32>().is_err());
    assert_eq!(" 2 ".trim().parse::<u32>(), Ok(2));

    propagate();
}

// Code 17.9.4
fn total_units(texts: &[&str]) -> Result<u32, String> {
    let quantities = texts
        .iter()
        .map(|text| {
            text.parse::<u32>()
                .map_err(|_| format!("bad quantity '{text}'"))
        })
        .collect::<Result<Vec<u32>, String>>()?;
    Ok(quantities.iter().sum())
}

fn propagate() {
    let column = ["2", "1", "1", "3", "0"];
    let typed = ["2", "x", "3", ""];

    match total_units(&column) {
        Ok(units) => println!("units in the column: {units}"),
        Err(error) => println!("units in the column: {error}"),
    }
    match total_units(&typed) {
        Ok(units) => println!("units typed: {units}"),
        Err(error) => println!("units typed: {error}"),
    }

    // Takeaway 3
    assert_eq!(total_units(&column), Ok(7));
    assert_eq!(total_units(&typed), Err(String::from("bad quantity 'x'")));
}

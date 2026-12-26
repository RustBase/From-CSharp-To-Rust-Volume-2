// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.6.2
use std::panic;

fn main() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // map picks the value, the consumer at the end gives one answer
    let revenue: u32 = orders.iter().map(|order| order.2 * order.3).sum();
    let paid = orders.iter().filter(|order| order.2 > 0).count();
    println!("revenue: {revenue}, paid lines: {paid}");
    let average = revenue as f64 / orders.len() as f64;
    println!("average line: {average}");
    if let Some(cheapest) = orders.iter().map(|order| order.2 * order.3).min() {
        println!("cheapest line: {cheapest}");
    }

    // max_by_key gives back the whole order
    if let Some(dearest) = orders.iter().max_by_key(|order| order.2 * order.3) {
        println!("dearest line: {}'s {}", dearest.0, dearest.1);
    }

    // Takeaway 1: the turbofish on sum gives the same revenue
    assert_eq!(orders.iter().map(|order| order.2 * order.3).sum::<u32>(), 4250);
    // Takeaway 4: on an empty list, sum is 0 and min is None
    let empty: Vec<(&str, &str, u32, u32)> = Vec::new();
    assert_eq!(empty.iter().map(|order| order.2 * order.3).sum::<u32>(), 0);
    assert_eq!(empty.iter().map(|order| order.2 * order.3).min(), None);
    // Watch out: an empty average is NaN in f64 and a panic in u32
    assert!((0.0_f64 / empty.len() as f64).is_nan());
    panic::set_hook(Box::new(|_| {}));
    let divided = panic::catch_unwind(|| 0_u32 / empty.len() as u32);
    assert!(divided.is_err());
    // Watch out: a debug build panics when sum overflows; checked_add sees it
    let big = [u32::MAX, 1];
    if cfg!(debug_assertions) {
        assert!(panic::catch_unwind(|| big.iter().sum::<u32>()).is_err());
    }
    let _ = panic::take_hook();
    let checked = big
        .iter()
        .try_fold(0_u32, |total, &value| total.checked_add(value));
    assert_eq!(checked, None);
    // Watch out: on a tie, max_by_key returns the last and min_by_key the first
    let teas = || orders.iter().filter(|order| order.1 == "tea");
    assert_eq!(teas().max_by_key(|order| order.3).map(|order| order.0), Some("Sam"));
    assert_eq!(
        teas().min_by_key(|order| order.3).map(|order| order.0),
        Some("John Smith")
    );

    mean_and_median();
    spread_of_the_week();
}

// Code 17.6.4
fn mean(values: &[f64]) -> Option<f64> {
    let count = values.len() as f64;
    (count > 0.0).then(|| values.iter().sum::<f64>() / count)
}

fn median(values: &[f64]) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let half = sorted.len() / 2;
    match sorted.len() {
        0 => None,
        size if size % 2 == 0 => Some((sorted[half - 1] + sorted[half]) / 2.0),
        _ => Some(sorted[half]),
    }
}

fn mean_and_median() {
    let week = [11.0, 7.0, 12.0, 9.0, 11.0];
    if let (Some(average), Some(middle)) = (mean(&week), median(&week)) {
        println!("mean: {average}, median: {middle}");
    }
    if mean(&[]).is_none() {
        println!("empty week: no mean");
    }

    // Takeaway 6: median sorts a copy, so the week keeps its order
    assert_eq!(week[0], 11.0);
    // Takeaway 6: an even count averages the two middle values
    assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
    assert_eq!(median(&[]), None);
    // Watch out: an f64 list has no max(); fold with f64::max, or max_by with total_cmp
    assert_eq!(week.iter().copied().fold(f64::NEG_INFINITY, f64::max), 12.0);
    assert_eq!(week.iter().copied().max_by(f64::total_cmp), Some(12.0));
}

// Code 17.6.6
fn standard_deviation(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let average = mean(values)?;
    let squares: f64 = values.iter().map(|day| (day - average).powi(2)).sum();
    Some((squares / (values.len() - 1) as f64).sqrt())
}

fn spread_of_the_week() {
    let week = [11.0, 7.0, 12.0, 9.0, 11.0];
    if let Some(spread) = standard_deviation(&week) {
        println!("standard deviation: {spread}");
    }
    if standard_deviation(&[11.0]).is_none() {
        println!("one day: no standard deviation");
    }

    // Watch out: the population form divides by n and is smaller
    let average = mean(&week).unwrap_or(0.0);
    let squares: f64 = week.iter().map(|day| (day - average).powi(2)).sum();
    let population = (squares / week.len() as f64).sqrt();
    assert_eq!(squares, 16.0);
    assert!(population < 2.0);
    assert_eq!((population * 1000.0).round(), 1789.0);
}

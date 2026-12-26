// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.5.2
fn main() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let mut priced = 0;
    let line_totals = orders.iter().map(|order| {
        priced += 1;
        println!("    pricing {}", order.1);
        order.2 * order.3
    });
    println!("query defined");
    for (index, total) in line_totals.enumerate() {
        println!("    total {index}: {total}");
        if total > 1000 {
            println!("    over 1000, stop");
            break;
        }
    }
    println!("stopped after {priced} of {} lines", orders.len());

    // Watch out: a chain that is never consumed never runs its closure
    let mut touched = 0;
    let unused = orders.iter().map(|order| {
        touched += 1;
        order.2
    });
    drop(unused);
    assert_eq!(touched, 0);
    // Watch out: a cloned chain starts again from the first order
    let again = orders.iter().map(|order| order.2 * order.3);
    let revenue_again: u32 = again.clone().sum();
    assert_eq!(revenue_again, 4250);
    assert_eq!(again.max(), Some(1350));
    // Watch out: the same chain built twice runs twice
    let mut runs = 0;
    let mut paid_lines = || {
        runs += 1;
        orders.iter().filter(|order| order.2 > 0).count()
    };
    assert_eq!(paid_lines(), 4);
    assert_eq!(paid_lines(), 4);
    assert_eq!(runs, 2);

    run_once();
}

// Code 17.5.4
fn run_once() {
    let orders: Vec<(&str, &str, u32, u32)> = vec![
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    let mut priced = 0;
    // collect runs the chain now, once
    let totals: Vec<u32> = orders
        .iter()
        .map(|order| {
            priced += 1;
            order.2 * order.3
        })
        .collect();
    let revenue: u32 = totals.iter().sum();
    let biggest = totals.iter().max().copied().unwrap_or(0);
    println!("revenue {revenue}, biggest line {biggest}");
    println!("collected {} totals, priced {priced} lines", totals.len());

    // Takeaway 4: reading the Vec again prices nothing
    let revenue_twice: u32 = totals.iter().sum::<u32>() + totals.iter().sum::<u32>();
    assert_eq!(revenue_twice, 8500);
    assert_eq!(priced, 5);
}

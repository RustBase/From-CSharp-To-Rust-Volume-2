// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.5.2
fn main() {
    let last_month: [(u8, i32); 2] = [(30, -25), (31, 80)];
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // chain runs one iterator after the other
    let two_months: Vec<i32> = last_month
        .iter()
        .chain(transactions.iter())
        .map(|transaction| transaction.1)
        .collect();
    println!("two months: {two_months:?}");
    println!("net over two months: {}", two_months.iter().sum::<i32>());

    // Watch out: chain is lazy, so take(3) reads only three items
    let mut looked_at = 0;
    let first_three: Vec<(u8, i32)> = last_month
        .iter()
        .chain(transactions.iter())
        .inspect(|_| looked_at += 1)
        .take(3)
        .copied()
        .collect();
    assert_eq!(first_three, [(30, -25), (31, 80), (1, 120)]);
    assert_eq!(looked_at, 3);
    // Watch out: into_iter on both sides also works, items are tuples
    let both: Vec<(u8, i32)> =
        last_month.into_iter().chain(transactions).collect();
    assert_eq!(both.len(), 8);

    cut_a_page();
    flatten_the_weeks();
}

// Code 18.5.4
fn cut_a_page() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    let page_size = 3;
    for page in 1..=3 {
        // skip the pages before this one, then take one page
        let items: Vec<(u8, i32)> = transactions
            .iter()
            .skip((page - 1) * page_size)
            .take(page_size)
            .copied()
            .collect();
        println!("    page {page}: {items:?}");
    }

    // Takeaway 2: the page after the last one is empty
    assert_eq!(transactions.iter().skip(6).take(3).count(), 0);
    // Takeaway 3: take(10) on six items gives six
    assert_eq!(transactions.iter().take(10).count(), 6);
    // Watch out: a range past the end panics, get gives None
    assert_eq!(transactions.get(6..9), None);
    std::panic::set_hook(Box::new(|_| {}));
    let past_end = 6..9;
    assert!(std::panic::catch_unwind(|| transactions[past_end].len()).is_err());
    let _ = std::panic::take_hook();
}

// Code 18.5.6
fn flatten_the_weeks() {
    let weeks: Vec<Vec<(u8, i32)>> = vec![
        vec![(1, 120), (1, -45), (2, -30)],
        vec![(4, 200), (4, -15), (5, -60)],
    ];

    // flatten runs the inner lists together, one after the other
    let month: Vec<(u8, i32)> = weeks.iter().flatten().copied().collect();
    let net: i32 = month.iter().map(|transaction| transaction.1).sum();
    println!("from the weeks: {} transactions, net {net}", month.len());

    // Takeaway 4: flat_map with the identity is the same as flatten
    let with_flat_map: Vec<(u8, i32)> =
        weeks.iter().flat_map(|week| week.iter()).copied().collect();
    assert_eq!(with_flat_map, month);
    assert_eq!(month[3], (4, 200));
    // Watch out: flatten also drops the Nones from a list of Options
    let parsed = [Some(120), None, Some(-45)];
    let amounts: Vec<i32> = parsed.into_iter().flatten().collect();
    assert_eq!(amounts, [120, -45]);
}

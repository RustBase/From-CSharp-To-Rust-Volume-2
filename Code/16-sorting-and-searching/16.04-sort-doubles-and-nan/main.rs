// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.4.2
fn main() {
    let paces: Vec<f64> = vec![4.52, 4.43, f64::NAN, 5.02];
    println!("paces: {paces:?}");

    // total_cmp gives every value a place, a positive NaN after every number
    let mut nan_last = paces.clone();
    nan_last.sort_by(f64::total_cmp);
    println!("NaN last: {nan_last:?}");

    // Takeaway 2: the closure form sorts the same way
    let mut with_closure = paces.clone();
    with_closure.sort_by(|left, right| left.total_cmp(right));
    assert_eq!(format!("{with_closure:?}"), format!("{nan_last:?}"));
    // Takeaway 1: NaN compares as neither less, equal nor greater
    let nan = f64::NAN;
    assert!(nan != nan);
    assert_eq!(nan.partial_cmp(&1.0), None);
    // Watch out: descending with total_cmp puts NaN first
    let mut slowest_first = paces.clone();
    slowest_first.sort_by(|left, right| right.total_cmp(left));
    assert!(slowest_first[0].is_nan());
    assert_eq!(slowest_first[1], 5.02);
    // Watch out: partial_cmp(...).unwrap() panics when it meets NaN
    std::panic::set_hook(Box::new(|_| {}));
    let panicked = std::panic::catch_unwind(|| {
        let mut with_nan: Vec<f64> = vec![4.52, 4.43, f64::NAN, 5.02];
        with_nan.sort_by(|left, right| left.partial_cmp(right).unwrap());
    })
    .is_err();
    let _ = std::panic::take_hook();
    assert!(panicked);
    // Watch out: f64::NAN is positive, but a NaN with the sign bit set sorts first
    assert!(f64::NAN.is_sign_positive());
    let mut with_negative_nan: Vec<f64> = vec![4.52, -f64::NAN, 4.43];
    with_negative_nan.sort_by(f64::total_cmp);
    assert!(with_negative_nan[0].is_nan());
    assert_eq!(with_negative_nan[1], 4.43);

    leave_out_nan();
}

// Code 16.4.4
fn leave_out_nan() {
    let paces: Vec<f64> = vec![4.52, 4.43, f64::NAN, 5.02];

    // keep the runners who finished, then sort what is left
    let mut finished = paces.clone();
    finished.retain(|pace| !pace.is_nan());
    finished.sort_by(f64::total_cmp);
    println!("finished only: {finished:?}");

    // Takeaway 3: with no NaN left, partial_cmp(...).unwrap() is safe
    let mut partial = paces.clone();
    partial.retain(|pace| !pace.is_nan());
    partial.sort_by(|left, right| left.partial_cmp(right).unwrap());
    assert_eq!(partial, finished);
}

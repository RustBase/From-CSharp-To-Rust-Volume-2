// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.5.2
fn main() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    let weekdays = &steps[0..5];
    let weekend = &steps[5..];
    println!("weekdays: {weekdays:?}");
    println!("weekend: {weekend:?}");

    let mut midweek = steps[2..5].to_vec();
    midweek[0] = 0;
    println!("midweek copy: {midweek:?}");
    println!("Wednesday is still: {}", steps[2]);

    // Takeaway 1: a slice has len, indexing and first, like the Vec
    assert_eq!(weekend.len(), 2);
    assert_eq!(weekdays[4], 3900);
    assert_eq!(weekend.first(), Some(&7700));
    // Takeaway 3: ..5 starts at the front
    assert_eq!(&steps[..5], weekdays);
    // Watch out: GetRange(2, 3) is &steps[2..2 + 3]
    assert_eq!(&steps[2..2 + 3], &[6500, 12000, 3900]);
    // Watch out: get with a range returns None past the end
    assert_eq!(steps.get(5..9), None);
    assert_eq!(steps.get(5..7), Some(&[7700, 9800][..]));
    // Watch out: a range past the end panics
    std::panic::set_hook(Box::new(|_| {}));
    let past_end = std::panic::catch_unwind(|| steps[5..9].len());
    let _ = std::panic::take_hook();
    assert!(past_end.is_err());
    // Takeaway 4: a mutable slice writes through to the list
    let mut corrected = steps.clone();
    let first_two = &mut corrected[0..2];
    first_two[0] = 4300;
    assert_eq!(corrected[0], 4300);

    slice_patterns();
}

// Code 11.5.4
fn describe(days: &[u32]) -> String {
    match days {
        [] => String::from("nothing logged yet"),
        [only] => format!("one day, {only} steps"),
        [monday, tuesday, rest @ ..] => {
            let later = rest.len();
            format!("Mon {monday}, Tue {tuesday}, then {later} more days")
        }
    }
}

fn slice_patterns() {
    let john: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let mary: Vec<u32> = vec![5000];
    let sam: Vec<u32> = Vec::new();

    println!("John Smith: {}", describe(&john));
    println!("Mary: {}", describe(&mary));
    println!("Sam: {}", describe(&sam));
    if let [first, .., last] = john.as_slice() {
        println!("John Smith went from {first} to {last}");
    }

    // Takeaway 6: rest is a view of the same items as &john[2..]
    if let [_, _, rest @ ..] = john.as_slice() {
        assert_eq!(rest, &john[2..]);
        assert_eq!(rest.as_ptr(), john[2..].as_ptr());
    }
    // Takeaway 7: let else binds the names or runs the else block
    let [monday, others @ ..] = john.as_slice() else {
        panic!("John Smith logged nothing");
    };
    assert_eq!(*monday, 4200);
    assert_eq!(others.len(), 6);
}

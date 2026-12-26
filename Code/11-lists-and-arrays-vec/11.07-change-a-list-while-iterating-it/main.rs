// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.7.2
fn main() {
    let mut steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    for index in (0..steps.len()).rev() {
        if steps[index] < 5000 {
            println!("    removing day {index}: {}", steps[index]);
            steps.remove(index);
        }
    }
    println!("active days: {steps:?}");

    // Takeaway 3: retain gives the same list in one call
    let mut retained: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    retained.retain(|day| *day >= 5000);
    assert_eq!(retained, steps);
    // Takeaway 4: a loop over one list can push to another
    let week: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let mut kept = Vec::new();
    for day in &week {
        if *day >= 5000 {
            kept.push(*day);
        }
    }
    assert_eq!(kept, steps);
    // Watch out: a forward loop that always moves on skips an item
    let mut skipped: Vec<u32> = vec![4200, 3900, 8100];
    let mut index = 0;
    while index < skipped.len() {
        if skipped[index] < 5000 {
            skipped.remove(index);
        }
        index += 1;
    }
    assert_eq!(skipped, vec![3900, 8100]);
    // Watch out: a forward loop that moves on only when it keeps an item
    let mut forward: Vec<u32> = vec![4200, 3900, 8100];
    let mut index = 0;
    while index < forward.len() {
        if forward[index] < 5000 {
            forward.remove(index);
        } else {
            index += 1;
        }
    }
    assert_eq!(forward, vec![8100]);
    // Watch out: the range 0..steps.len() is worked out once, so a forward
    // for loop that removes runs past the end and panics
    std::panic::set_hook(Box::new(|_| {}));
    let past_end = std::panic::catch_unwind(|| {
        let mut week: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
        for index in 0..week.len() {
            if week[index] < 5000 {
                week.remove(index);
            }
        }
    });
    let _ = std::panic::take_hook();
    assert!(past_end.is_err());

    change_in_place();
}

// Code 11.7.4
fn change_in_place() {
    let mut steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];

    for day in &mut steps {
        *day += 300;
    }
    println!("with warm-up: {steps:?}");

    // Takeaway 5: the length did not change
    assert_eq!(steps.len(), 7);
    assert_eq!(steps[0], 4500);
}

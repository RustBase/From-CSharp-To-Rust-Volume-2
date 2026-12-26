// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.10.2
// reads only, so it borrows a slice
fn weekly_total(week: &[u32]) -> u32 {
    let mut total = 0;
    for day in week {
        total += day;
    }
    total
}

// changes the list itself, so it borrows the Vec mutably
fn add_day(week: &mut Vec<u32>, day: u32) {
    week.push(day);
}

fn main() {
    let mut steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700];
    println!("Mon to Sat: {} steps", weekly_total(&steps));
    add_day(&mut steps, 9800);
    println!("with Sunday: {} steps", weekly_total(&steps));
    println!("days: {}", steps.len());

    // Takeaway 2: a &[u32] parameter takes an array or part of a list too
    assert_eq!(weekly_total(&[4200, 8100]), 12300);
    assert_eq!(weekly_total(&steps[..2]), 12300);
    // Takeaway 3: the caller's own list grew
    assert_eq!(steps.len(), 7);
    assert_eq!(steps.last(), Some(&9800));
    // Watch out: a &mut [u32] changes the values, not the length
    let mut synced: Vec<u32> = vec![4200, 99999, 6500];
    clear_glitches(&mut synced);
    assert_eq!(synced, [4200, 0, 6500]);
    // Watch out: a &Vec<u32> parameter takes only a Vec
    assert_eq!(weekly_total_vec(&steps), 52200);

    hand_over();
}

fn clear_glitches(week: &mut [u32]) {
    for day in week {
        if *day > 50000 {
            *day = 0;
        }
    }
}

#[allow(clippy::ptr_arg)]
fn weekly_total_vec(week: &Vec<u32>) -> u32 {
    weekly_total(week)
}

// Code 11.10.4
// keeps the week, so it takes the Vec by value
fn archive(week: Vec<u32>, season: &mut Vec<u32>) {
    season.extend(week);
}

fn hand_over() {
    let steps: Vec<u32> = vec![4200, 8100, 6500, 12000, 3900, 7700, 9800];
    let mut season: Vec<u32> = Vec::new();
    archive(steps, &mut season);
    println!("season: {} days", season.len());

    // Takeaway 4: the days now live in season
    assert_eq!(weekly_total(&season), 52200);
}

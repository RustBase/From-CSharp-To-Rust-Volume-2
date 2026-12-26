// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.3.2
fn main() {
    let mut grid: Vec<Vec<u16>> =
        vec![vec![5, 0, 2, 7], vec![1, 3, 0, 4], vec![6, 2, 8, 0]];

    for (row, aisle) in grid.iter().enumerate() {
        println!("    aisle {row}: {aisle:?}");
    }
    println!("aisle 1, bay 2: {}", grid[1][2]);

    let mut total: u16 = 0;
    for aisle in &grid {
        for count in aisle {
            total += count;
        }
    }
    println!("total stock: {total}");

    grid[1][2] = 9;
    println!("after restock, aisle 1: {:?}", grid[1]);

    // Takeaway 1: the same two-step index as C#
    assert_eq!(grid[1][2], 9);
    assert_eq!(grid[0][3], 7);
    // Takeaway 2: the loops borrowed the grid, which is still usable
    assert_eq!(total, 38);
    assert_eq!(grid.len(), 3);
    // Takeaway 5: {:?} prints a row with brackets and commas
    assert_eq!(format!("{:?}", grid[0]), "[5, 0, 2, 7]");

    // Watch out: get returns None for a bay that is not there
    assert_eq!(grid.get(3), None);
    let mut found = None;
    if let Some(aisle) = grid.get(0) {
        found = aisle.get(3);
    }
    assert_eq!(found, Some(&7));

    // Watch out: grid[3][0] panics
    std::panic::set_hook(Box::new(|_| {}));
    let past_end = std::panic::catch_unwind(|| grid[3][0]);
    let _ = std::panic::take_hook();
    assert!(past_end.is_err());

    empty_and_ragged();
}

// Code 15.3.4
fn empty_and_ragged() {
    // three separate rows of four zeros
    let fresh: Vec<Vec<u16>> = vec![vec![0; 4]; 3];
    println!("new grid: {} aisles of {} bays", fresh.len(), fresh[0].len());

    let mut racks: Vec<Vec<u16>> = Vec::new();
    racks.push(vec![4, 1]);
    racks.push(vec![3]);
    racks.push(vec![2, 2, 5]);
    for (row, rack) in racks.iter().enumerate() {
        println!("    rack {row}, length {}: {rack:?}", rack.len());
    }

    // Takeaway 3: every row of fresh is zeros
    assert_eq!(fresh, [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
    // Takeaway 4: each row has its own length
    assert_eq!(racks[0].len(), 2);
    assert_eq!(racks[1].len(), 1);
    assert_eq!(racks[2].len(), 3);

    // Watch out: vec![row; n] clones the row, so the rows are independent
    let mut copies: Vec<Vec<u16>> = vec![vec![0; 4]; 3];
    copies[0][0] = 9;
    assert_eq!(copies[1][0], 0);
    assert_eq!(copies[0][0], 9);

    // Watch out: rack 1 has one bay, so get(1) is None and [1] panics
    assert_eq!(racks[1].get(1), None);
    std::panic::set_hook(Box::new(|_| {}));
    let short_row = std::panic::catch_unwind(|| racks[1][1]);
    let _ = std::panic::take_hook();
    assert!(short_row.is_err());
}

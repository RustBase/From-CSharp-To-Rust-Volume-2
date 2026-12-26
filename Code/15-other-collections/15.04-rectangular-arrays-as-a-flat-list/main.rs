// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.4.2
fn main() {
    let rows: usize = 3;
    let cols: usize = 4;
    // row after row: aisle 0, then aisle 1, then aisle 2
    let mut grid: Vec<u16> = vec![
        5, 0, 2, 7,
        1, 3, 0, 4,
        6, 2, 8, 0,
    ];
    println!("{rows} aisles by {cols} bays, {} cells", grid.len());
    println!("aisle 1, bay 2: {}", grid[1 * cols + 2]);

    let bay = 3;
    let mut column: Vec<u16> = Vec::new();
    for row in 0..rows {
        column.push(grid[row * cols + bay]);
    }
    println!("bay {bay} down the aisles: {column:?}");

    grid[1 * cols + 2] = 9;
    println!("after restock, aisle 1, bay 2: {}", grid[1 * cols + 2]);

    // Takeaway 1: aisle 1, bay 2 is index 6 of the flat Vec
    assert_eq!(1 * cols + 2, 6);
    assert_eq!(grid[6], 9);
    // Takeaway 2 and Watch out: len counts cells, not rows
    assert_eq!(grid.len(), rows * cols);
    assert_eq!(grid.len(), 12);
    // Takeaway 5: a fixed-size array of arrays is one block too
    let shelf: [[u16; 4]; 3] = [[5, 0, 2, 7], [1, 3, 9, 4], [6, 2, 8, 0]];
    assert_eq!(shelf[1][2], grid[1 * cols + 2]);
    assert_eq!(shelf.as_flattened(), grid.as_slice());

    // Watch out: a bay past the end of an aisle reads the next aisle
    assert_eq!(grid[0 * cols + 4], 1);
    // Watch out: cell_index refuses it, and an index past the Vec panics
    assert_eq!(cell_index(1, 2, cols), 6);
    std::panic::set_hook(Box::new(|_| {}));
    let checked = std::panic::catch_unwind(|| cell_index(0, 4, cols));
    let past_end = std::panic::catch_unwind(|| grid[3 * cols]);
    let _ = std::panic::take_hook();
    assert!(checked.is_err());
    assert!(past_end.is_err());

    // Watch out: chunks gives a short last row, chunks_exact leaves it out
    let short = &grid[..11];
    let mut full_rows = 0;
    let mut last_len = 0;
    for aisle in short.chunks(cols) {
        full_rows += 1;
        last_len = aisle.len();
    }
    assert_eq!(full_rows, 3);
    assert_eq!(last_len, 3);
    let mut exact_rows = 0;
    for _aisle in short.chunks_exact(cols) {
        exact_rows += 1;
    }
    assert_eq!(exact_rows, 2);

    whole_aisles();
}

// Watch out: the index of a cell, refusing a bay past the end of the aisle
fn cell_index(row: usize, col: usize, cols: usize) -> usize {
    assert!(col < cols, "bay {col} is past the end of the aisle");
    row * cols + col
}

// Code 15.4.4
fn whole_aisles() {
    let cols: usize = 4;
    let grid: Vec<u16> = vec![5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];

    // chunks cuts the flat Vec into slices of cols cells, one per aisle
    for (row, aisle) in grid.chunks(cols).enumerate() {
        let mut total: u16 = 0;
        for count in aisle {
            total += count;
        }
        println!("    aisle {row}: {aisle:?}, total {total}");
    }

    // one aisle is a slice of the flat Vec, with no copy
    let chosen = 1;
    let aisle = &grid[chosen * cols..(chosen + 1) * cols];
    println!("aisle {chosen} on its own: {aisle:?}");

    // Takeaway 3: each chunk is a slice into grid, not a copy
    let mut starts: Vec<*const u16> = Vec::new();
    for chunk in grid.chunks(cols) {
        starts.push(chunk.as_ptr());
    }
    assert_eq!(starts[1], grid[4..].as_ptr());
    // Takeaway 4: the slice points into grid
    assert_eq!(aisle.as_ptr(), grid[4..].as_ptr());
    assert_eq!(aisle, [1, 3, 0, 4]);
}

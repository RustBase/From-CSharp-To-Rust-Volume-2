// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.5.2
fn main() {
    let grid: Vec<Vec<u16>> =
        vec![vec![5, 0, 2, 7], vec![1, 3, 0, 4], vec![6, 2, 8, 0]];
    let rows = grid.len();
    let cols = grid[0].len();

    // the new grid has the shape turned round: cols rows of rows cells
    let mut transposed: Vec<Vec<u16>> = vec![vec![0; rows]; cols];
    for r in 0..rows {
        for c in 0..cols {
            transposed[c][r] = grid[r][c];
        }
    }

    println!("{cols} bays by {rows} aisles:");
    for (b, bay) in transposed.iter().enumerate() {
        let mut total: u16 = 0;
        for count in bay {
            total += count;
        }
        println!("    bay {b}: {bay:?}, total {total}");
    }

    // Takeaway 1: the new grid is 4 rows of 3
    assert_eq!(transposed.len(), 4);
    assert_eq!(transposed[0].len(), 3);
    // Takeaway 3: transposing twice gives the grid back
    let mut back: Vec<Vec<u16>> = vec![vec![0; cols]; rows];
    for r in 0..cols {
        for c in 0..rows {
            back[c][r] = transposed[r][c];
        }
    }
    assert_eq!(back, grid);

    // Watch out: a square grid can be transposed in place
    let mut corner: Vec<Vec<u16>> =
        vec![vec![5, 0, 2], vec![1, 3, 0], vec![6, 2, 8]];
    for r in 0..3 {
        for c in (r + 1)..3 {
            (corner[r][c], corner[c][r]) = (corner[c][r], corner[r][c]);
        }
    }
    assert_eq!(corner, [[5, 1, 6], [0, 3, 2], [2, 0, 8]]);

    // Watch out: the new grid in the old shape panics, and so does a short row
    let ragged: Vec<Vec<u16>> =
        vec![vec![5, 0, 2, 7], vec![1, 3], vec![6, 2, 8, 0]];
    std::panic::set_hook(Box::new(|_| {}));
    let wrong_shape = std::panic::catch_unwind(|| {
        let mut out: Vec<Vec<u16>> = vec![vec![0; cols]; rows];
        for r in 0..rows {
            for c in 0..cols {
                out[c][r] = grid[r][c];
            }
        }
        out
    });
    let short_row = std::panic::catch_unwind(|| {
        let mut out: Vec<Vec<u16>> = vec![vec![0; rows]; cols];
        for r in 0..rows {
            for c in 0..cols {
                out[c][r] = ragged[r][c];
            }
        }
        out
    });
    let _ = std::panic::take_hook();
    assert!(wrong_shape.is_err());
    assert!(short_row.is_err());

    flat_layout();
}

// Code 15.5.4
fn flat_layout() {
    let flat: Vec<u16> = vec![5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];
    let (rows, cols) = (3, 4);

    let mut flat_t: Vec<u16> = vec![0; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            flat_t[c * rows + r] = flat[r * cols + c];
        }
    }
    println!("transposed: {flat_t:?}");
    // after the transpose a row is rows cells long
    let bay = &flat_t[1 * rows..2 * rows];
    println!("bay 1: {bay:?}");

    // Takeaway 4: the same twelve cells in a new order
    let mut sorted_before = flat.clone();
    let mut sorted_after = flat_t.clone();
    sorted_before.sort();
    sorted_after.sort();
    assert_eq!(sorted_before, sorted_after);
    // Watch out: the old row length lands on the wrong cell, with no error
    assert_eq!(flat_t[1 * rows + 0], 0);
    assert_eq!(flat_t[1 * cols + 0], 3);
    // Takeaway 4: bay 1 is the slice of cells 3 to 5
    assert_eq!(bay, &flat_t[3..6]);
    assert_eq!(bay, [0, 3, 2]);
}

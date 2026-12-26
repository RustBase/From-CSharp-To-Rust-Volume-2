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
    for row in 0..rows {
        for col in 0..cols {
            transposed[col][row] = grid[row][col];
        }
    }

    println!("{cols} bays by {rows} aisles:");
    for (bay, counts) in transposed.iter().enumerate() {
        let mut total: u16 = 0;
        for count in counts {
            total += count;
        }
        println!("    bay {bay}: {counts:?}, total {total}");
    }

    // Takeaway 1: the new grid is 4 rows of 3
    assert_eq!(transposed.len(), 4);
    assert_eq!(transposed[0].len(), 3);
    // Takeaway 3: transposing twice gives the grid back
    let mut back: Vec<Vec<u16>> = vec![vec![0; cols]; rows];
    for row in 0..cols {
        for col in 0..rows {
            back[col][row] = transposed[row][col];
        }
    }
    assert_eq!(back, grid);

    // Watch out: a square grid can be transposed in place
    let mut corner: Vec<Vec<u16>> =
        vec![vec![5, 0, 2], vec![1, 3, 0], vec![6, 2, 8]];
    for row in 0..3 {
        for col in (row + 1)..3 {
            (corner[row][col], corner[col][row]) =
                (corner[col][row], corner[row][col]);
        }
    }
    assert_eq!(corner, [[5, 1, 6], [0, 3, 2], [2, 0, 8]]);

    // Watch out: the new grid in the old shape panics, and so does a short row
    let ragged: Vec<Vec<u16>> =
        vec![vec![5, 0, 2, 7], vec![1, 3], vec![6, 2, 8, 0]];
    std::panic::set_hook(Box::new(|_| {}));
    let wrong_shape = std::panic::catch_unwind(|| {
        let mut out: Vec<Vec<u16>> = vec![vec![0; cols]; rows];
        for row in 0..rows {
            for col in 0..cols {
                out[col][row] = grid[row][col];
            }
        }
        out
    });
    let short_row = std::panic::catch_unwind(|| {
        let mut out: Vec<Vec<u16>> = vec![vec![0; rows]; cols];
        for row in 0..rows {
            for col in 0..cols {
                out[col][row] = ragged[row][col];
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

    let mut flat_transposed: Vec<u16> = vec![0; rows * cols];
    for row in 0..rows {
        for col in 0..cols {
            flat_transposed[col * rows + row] = flat[row * cols + col];
        }
    }
    println!("transposed: {flat_transposed:?}");
    // after the transpose a row is rows cells long
    let bay = &flat_transposed[1 * rows..2 * rows];
    println!("bay 1: {bay:?}");

    // Takeaway 4: the same twelve cells in a new order
    let mut sorted_before = flat.clone();
    let mut sorted_after = flat_transposed.clone();
    sorted_before.sort();
    sorted_after.sort();
    assert_eq!(sorted_before, sorted_after);
    // Watch out: the old row length lands on the wrong cell, with no error
    assert_eq!(flat_transposed[1 * rows + 0], 0);
    assert_eq!(flat_transposed[1 * cols + 0], 3);
    // Takeaway 4: bay 1 is the slice of cells 3 to 5
    assert_eq!(bay, &flat_transposed[3..6]);
    assert_eq!(bay, [0, 3, 2]);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.10.2
use nalgebra::Matrix3x4;
use ndarray::{Array2, Axis, array, s};

fn main() {
    let grid = array![
        [5.0, 0.0, 2.0, 7.0],
        [1.0, 3.0, 0.0, 4.0],
        [6.0, 2.0, 8.0, 0.0],
    ];
    let shape = grid.shape();
    println!("shape: {} x {}", shape[0], shape[1]);
    println!("cell (2, 3): {}", grid[[2, 3]]);
    // a row and a column are views onto the grid, not copies
    println!("aisle 1: {}", grid.row(1));
    println!("bay 2: {}", grid.column(2));
    // aisles 1 and 2, bays 1 and 2
    let block = grid.slice(s![1..3, 1..3]);
    for row in 0..2 {
        println!("    block row {row}: {}", block.row(row));
    }

    // Takeaway 2: a step in the slice, every second bay of every aisle
    let every_other = grid.slice(s![.., ..;2]);
    assert_eq!(every_other.shape(), [3, 2]);
    assert_eq!(every_other[[2, 1]], 8.0);
    // Watch out: the wrong number of values is an Err
    assert!(Array2::from_shape_vec((3, 4), vec![1.0, 2.0, 3.0]).is_err());
    let flat = vec![5.0, 0.0, 2.0, 7.0, 1.0, 3.0, 0.0, 4.0, 6.0, 2.0, 8.0, 0.0];
    let built = Array2::from_shape_vec((3, 4), flat.clone()).unwrap();
    assert_eq!(built, grid);
    // Watch out: an index past the end panics, get returns None
    assert_eq!(grid.get((3, 0)), None);
    assert_eq!(grid.get((2, 3)), Some(&0.0));
    assert_eq!(grid[(1, 2)], grid[[1, 2]]);
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(|| {
        let zeros = Array2::<f64>::zeros((3, 4));
        let aisle = zeros.shape()[0];
        zeros[[aisle, 0]]
    });
    let _ = std::panic::take_hook();
    assert!(caught.is_err());
    // Watch out: ndarray is row-major, nalgebra column-major
    assert_eq!(grid.as_slice(), Some(&flat[..]));
    let matrix = Matrix3x4::from_row_slice(&flat);
    assert_eq!(&matrix.as_slice()[..3], &[5.0, 1.0, 6.0]);

    totals_and_arithmetic();
    transpose_as_a_view();
    matrix_algebra();
}

// Code 15.10.4
fn totals_and_arithmetic() {
    let grid = array![
        [5.0, 0.0, 2.0, 7.0],
        [1.0, 3.0, 0.0, 4.0],
        [6.0, 2.0, 8.0, 0.0],
    ];
    // Axis(0) adds down the aisles, Axis(1) across the bays
    println!("bay totals: {}", grid.sum_axis(Axis(0)));
    println!("aisle totals: {}", grid.sum_axis(Axis(1)));
    println!("total: {}", grid.sum());
    // an operator on the whole array works cell by cell
    let scaled = &grid * 1.5;
    println!("scaled aisle 0: {}", scaled.row(0));

    // Takeaway 3: + between two arrays adds cell by cell
    let doubled = &grid + &grid;
    assert_eq!(doubled[[0, 3]], 14.0);
    assert_eq!(scaled.sum(), 57.0);
}

// Code 15.10.6
fn transpose_as_a_view() {
    let grid = array![
        [5.0, 0.0, 2.0, 7.0],
        [1.0, 3.0, 0.0, 4.0],
        [6.0, 2.0, 8.0, 0.0],
    ];
    // the same numbers, read with the axes swapped
    let turned = grid.t();
    let shape = turned.shape();
    println!("transposed shape: {} x {}", shape[0], shape[1]);
    println!("transposed row 0: {}", turned.row(0));

    // Watch out: t() is a view in a different order, to_owned copies
    assert!(grid.is_standard_layout());
    assert!(!turned.is_standard_layout());
    let copied = turned.to_owned();
    assert_eq!(copied[[3, 0]], 7.0);
}

// Code 15.10.8
fn matrix_algebra() {
    let grid = Matrix3x4::new(
        5.0, 0.0, 2.0, 7.0,
        1.0, 3.0, 0.0, 4.0,
        6.0, 2.0, 8.0, 0.0,
    );
    // a 3 x 4 matrix times a 4 x 3 one: the sizes are in the types
    let product = grid * grid.transpose();
    println!("product shape: {} x {}", product.nrows(), product.ncols());
    println!("product (0, 0): {}", product[(0, 0)]);
    println!("product (0, 1): {}", product[(0, 1)]);

    // Takeaway 4: the product is symmetric
    assert_eq!(product, product.transpose());
}

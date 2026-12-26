// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.5.1
{
    int[][] grid = [[5, 0, 2, 7], [1, 3, 0, 4], [6, 2, 8, 0]];
    var rows = grid.Length;
    var cols = grid[0].Length;

    // the new grid has the shape turned round: cols rows of rows cells
    var transposed = new int[cols][];
    for (var col = 0; col < cols; col++)
        transposed[col] = new int[rows];
    for (var row = 0; row < rows; row++)
    {
        for (var col = 0; col < cols; col++)
            transposed[col][row] = grid[row][col];
    }

    Console.WriteLine($"{cols} bays by {rows} aisles:");
    for (var bay = 0; bay < cols; bay++)
    {
        var total = 0;
        foreach (var count in transposed[bay])
            total += count;
        var cells = string.Join(", ", transposed[bay]);
        Console.WriteLine($"    bay {bay}: [{cells}], total {total}");
    }

    // Watch out: the new grid in the old shape throws
    try
    {
        var wrongShape = new int[rows][];
        for (var row = 0; row < rows; row++)
            wrongShape[row] = new int[cols];
        for (var row = 0; row < rows; row++)
        {
            for (var col = 0; col < cols; col++)
                wrongShape[col][row] = grid[row][col];
        }
        throw new Exception("the wrong shape should throw");
    }
    catch (IndexOutOfRangeException) { }

    // Watch out: a jagged input with a short row throws too
    int[][] ragged = [[5, 0, 2, 7], [1, 3], [6, 2, 8, 0]];
    try
    {
        var fromRagged = new int[cols, rows];
        for (var row = 0; row < rows; row++)
        {
            for (var col = 0; col < cols; col++)
                fromRagged[col, row] = ragged[row][col];
        }
        throw new Exception("the short row should throw");
    }
    catch (IndexOutOfRangeException) { }

    // Watch out: a square int[,] can be transposed in place with a tuple swap
    int[,] corner = { { 5, 0, 2 }, { 1, 3, 0 }, { 6, 2, 8 } };
    for (var row = 0; row < 3; row++)
    {
        for (var col = row + 1; col < 3; col++)
        {
            (corner[row, col], corner[col, row]) =
                (corner[col, row], corner[row, col]);
        }
    }
    if (corner[0, 1] != 1 || corner[0, 2] != 6 || corner[2, 0] != 2)
        throw new Exception("corner transposed in place");
}

// Code 15.5.3
{
    int[] flat = [5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];
    var (rows, cols) = (3, 4);

    var flatTransposed = new int[rows * cols];
    for (var row = 0; row < rows; row++)
    {
        for (var col = 0; col < cols; col++)
            flatTransposed[col * rows + row] = flat[row * cols + col];
    }
    Console.WriteLine($"transposed: [{string.Join(", ", flatTransposed)}]");
    // after the transpose a row is rows cells long
    var bay = flatTransposed[(1 * rows)..(2 * rows)];
    Console.WriteLine($"bay 1: [{string.Join(", ", bay)}]");

    // Takeaway 4: the range copies the cells into a new array
    bay[0] = 99;
    if (flatTransposed[3] != 0) throw new Exception("the range is a copy");
}

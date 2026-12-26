// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.5.1
{
    int[][] grid = [[5, 0, 2, 7], [1, 3, 0, 4], [6, 2, 8, 0]];
    var rows = grid.Length;
    var cols = grid[0].Length;

    // the new grid has the shape turned round: cols rows of rows cells
    var transposed = new int[cols][];
    for (var c = 0; c < cols; c++)
        transposed[c] = new int[rows];
    for (var r = 0; r < rows; r++)
    {
        for (var c = 0; c < cols; c++)
            transposed[c][r] = grid[r][c];
    }

    Console.WriteLine($"{cols} bays by {rows} aisles:");
    for (var b = 0; b < cols; b++)
    {
        var total = 0;
        foreach (var count in transposed[b])
            total += count;
        var cells = string.Join(", ", transposed[b]);
        Console.WriteLine($"    bay {b}: [{cells}], total {total}");
    }

    // Watch out: the new grid in the old shape throws
    try
    {
        var wrongShape = new int[rows][];
        for (var r = 0; r < rows; r++)
            wrongShape[r] = new int[cols];
        for (var r = 0; r < rows; r++)
        {
            for (var c = 0; c < cols; c++)
                wrongShape[c][r] = grid[r][c];
        }
        throw new Exception("the wrong shape should throw");
    }
    catch (IndexOutOfRangeException) { }

    // Watch out: a jagged input with a short row throws too
    int[][] ragged = [[5, 0, 2, 7], [1, 3], [6, 2, 8, 0]];
    try
    {
        var fromRagged = new int[cols, rows];
        for (var r = 0; r < rows; r++)
        {
            for (var c = 0; c < cols; c++)
                fromRagged[c, r] = ragged[r][c];
        }
        throw new Exception("the short row should throw");
    }
    catch (IndexOutOfRangeException) { }

    // Watch out: a square int[,] can be transposed in place with a tuple swap
    int[,] corner = { { 5, 0, 2 }, { 1, 3, 0 }, { 6, 2, 8 } };
    for (var r = 0; r < 3; r++)
    {
        for (var c = r + 1; c < 3; c++)
            (corner[r, c], corner[c, r]) = (corner[c, r], corner[r, c]);
    }
    if (corner[0, 1] != 1 || corner[0, 2] != 6 || corner[2, 0] != 2)
        throw new Exception("corner transposed in place");
}

// Code 15.5.3
{
    int[] flat = [5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];
    var (rows, cols) = (3, 4);

    var flatT = new int[rows * cols];
    for (var r = 0; r < rows; r++)
    {
        for (var c = 0; c < cols; c++)
            flatT[c * rows + r] = flat[r * cols + c];
    }
    Console.WriteLine($"transposed: [{string.Join(", ", flatT)}]");
    // after the transpose a row is rows cells long
    var bay = flatT[(1 * rows)..(2 * rows)];
    Console.WriteLine($"bay 1: [{string.Join(", ", bay)}]");

    // Takeaway 4: the range copies the cells into a new array
    bay[0] = 99;
    if (flatT[3] != 0) throw new Exception("the range is a copy");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.4.1
{
    int[,] grid =
    {
        { 5, 0, 2, 7 },
        { 1, 3, 0, 4 },
        { 6, 2, 8, 0 },
    };
    var rows = grid.GetLength(0);
    var cols = grid.GetLength(1);
    Console.WriteLine($"{rows} aisles by {cols} bays, {grid.Length} cells");
    Console.WriteLine($"aisle 1, bay 2: {grid[1, 2]}");

    var bay = 3;
    List<int> column = [];
    for (var r = 0; r < rows; r++)
        column.Add(grid[r, bay]);
    Console.WriteLine($"bay {bay} down the aisles: [{string.Join(", ", column)}]");

    grid[1, 2] = 9;
    Console.WriteLine($"after restock, aisle 1, bay 2: {grid[1, 2]}");

    // Watch out: Length counts every cell; Rank gives the dimensions
    if (grid.Length != 12) throw new Exception("Length is the number of cells");
    if (grid.Rank != 2) throw new Exception("int[,] has two dimensions");
    // Watch out: each index is checked against its own dimension
    try
    {
        _ = grid[0, 4];
        throw new Exception("grid[0, 4] should throw");
    }
    catch (IndexOutOfRangeException) { }
}

// Code 15.4.3
{
    int[,] grid = { { 5, 0, 2, 7 }, { 1, 3, 0, 4 }, { 6, 2, 8, 0 } };
    var cols = grid.GetLength(1);

    for (var r = 0; r < grid.GetLength(0); r++)
    {
        List<int> cells = [];
        var total = 0;
        for (var c = 0; c < cols; c++)
        {
            cells.Add(grid[r, c]);
            total += grid[r, c];
        }
        var text = string.Join(", ", cells);
        Console.WriteLine($"    aisle {r}: [{text}], total {total}");
    }

    // one aisle has to be copied out of an int[,]
    var row = 1;
    var aisle = new int[cols];
    for (var c = 0; c < cols; c++)
        aisle[c] = grid[row, c];
    Console.WriteLine($"aisle {row} on its own: [{string.Join(", ", aisle)}]");

    // Takeaway 4: the copy is separate from the grid
    aisle[0] = 99;
    if (grid[1, 0] != 1) throw new Exception("the copied aisle is separate");
}

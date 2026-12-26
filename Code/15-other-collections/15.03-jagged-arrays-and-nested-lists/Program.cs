// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.3.1
{
    int[][] grid = [[5, 0, 2, 7], [1, 3, 0, 4], [6, 2, 8, 0]];

    for (var row = 0; row < grid.Length; row++)
        Console.WriteLine($"    aisle {row}: [{string.Join(", ", grid[row])}]");
    Console.WriteLine($"aisle 1, bay 2: {grid[1][2]}");

    var total = 0;
    foreach (var aisle in grid)
    {
        foreach (var count in aisle)
            total += count;
    }
    Console.WriteLine($"total stock: {total}");

    grid[1][2] = 9;
    Console.WriteLine($"after restock, aisle 1: [{string.Join(", ", grid[1])}]");

    // Watch out: a bay that may not exist needs both lengths checked
    var (wantedRow, wantedCol) = (3, 0);
    if (wantedRow < grid.Length && wantedCol < grid[wantedRow].Length)
        throw new Exception("aisle 3 is missing");

    // Watch out: grid[3][0] throws IndexOutOfRangeException
    try
    {
        _ = grid[3][0];
        throw new Exception("grid[3][0] should throw");
    }
    catch (IndexOutOfRangeException) { }
}

// Code 15.3.3
{
    var fresh = new int[3][];
    for (var row = 0; row < fresh.Length; row++)
        fresh[row] = new int[4];
    Console.WriteLine($"new grid: {fresh.Length} aisles of {fresh[0].Length} bays");

    var racks = new List<List<int>>();
    racks.Add([4, 1]);
    racks.Add([3]);
    racks.Add([2, 2, 5]);
    for (var row = 0; row < racks.Count; row++)
    {
        var cells = string.Join(", ", racks[row]);
        Console.WriteLine($"    rack {row}, length {racks[row].Count}: [{cells}]");
    }

    // Takeaway 3: new int[3][] holds three empty slots until each is filled
    var slots = new int[3][];
    if (slots[0] is not null) throw new Exception("the slots start as null");

    // Watch out: Enumerable.Repeat with an array row shares one row
    var shared = Enumerable.Repeat(new int[4], 3).ToArray();
    shared[0][0] = 9;
    if (shared[1][0] != 9) throw new Exception("the rows are one shared array");
}

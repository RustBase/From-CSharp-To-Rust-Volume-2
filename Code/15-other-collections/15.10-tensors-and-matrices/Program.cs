// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.10.1
{
    double[,] grid = { { 5, 0, 2, 7 }, { 1, 3, 0, 4 }, { 6, 2, 8, 0 } };
    Console.WriteLine($"shape: {grid.GetLength(0)} x {grid.GetLength(1)}");
    Console.WriteLine($"cell (2, 3): {grid[2, 3]}");
    // a double[,] hands out no row or column, so both are copied
    var aisle = new List<double>();
    for (var bay = 0; bay < 4; bay++) aisle.Add(grid[1, bay]);
    Console.WriteLine($"aisle 1: [{string.Join(", ", aisle)}]");
    var column = new List<double>();
    for (var row = 0; row < 3; row++) column.Add(grid[row, 2]);
    Console.WriteLine($"bay 2: [{string.Join(", ", column)}]");
    // aisles 1 and 2, bays 1 and 2
    for (var row = 0; row < 2; row++)
    {
        var cells = $"[{grid[row + 1, 1]}, {grid[row + 1, 2]}]";
        Console.WriteLine($"    block row {row}: {cells}");
    }

    // Watch out: an index past the end throws
    var threw = false;
    try { _ = grid[3, 0]; }
    catch (IndexOutOfRangeException) { threw = true; }
    if (!threw) throw new Exception("grid[3, 0] throws");
    // Watch out: double[,] is stored row by row, as foreach shows
    var flat = new List<double>();
    foreach (var value in grid) flat.Add(value);
    if (string.Join(" ", flat) != "5 0 2 7 1 3 0 4 6 2 8 0")
        throw new Exception("double[,] is row-major");
}

// Code 15.10.3
{
    double[,] grid = { { 5, 0, 2, 7 }, { 1, 3, 0, 4 }, { 6, 2, 8, 0 } };
    var bayTotals = new double[4];
    var aisleTotals = new double[3];
    var total = 0.0;
    var scaled = new double[3, 4];
    for (var row = 0; row < 3; row++)
    {
        for (var bay = 0; bay < 4; bay++)
        {
            bayTotals[bay] += grid[row, bay];
            aisleTotals[row] += grid[row, bay];
            total += grid[row, bay];
            scaled[row, bay] = grid[row, bay] * 1.5;
        }
    }
    Console.WriteLine($"bay totals: [{string.Join(", ", bayTotals)}]");
    Console.WriteLine($"aisle totals: [{string.Join(", ", aisleTotals)}]");
    Console.WriteLine($"total: {total}");
    var first = $"[{scaled[0, 0]}, {scaled[0, 1]}, {scaled[0, 2]}, {scaled[0, 3]}]";
    Console.WriteLine($"scaled aisle 0: {first}");
}

// Code 15.10.5
{
    double[,] grid = { { 5, 0, 2, 7 }, { 1, 3, 0, 4 }, { 6, 2, 8, 0 } };
    // a new 4 x 3 array, every number copied across
    var turned = new double[4, 3];
    for (var row = 0; row < 3; row++)
    {
        for (var bay = 0; bay < 4; bay++) turned[bay, row] = grid[row, bay];
    }
    var rows = turned.GetLength(0);
    var cols = turned.GetLength(1);
    Console.WriteLine($"transposed shape: {rows} x {cols}");
    var first = $"[{turned[0, 0]}, {turned[0, 1]}, {turned[0, 2]}]";
    Console.WriteLine($"transposed row 0: {first}");
}

// Code 15.10.7
{
    double[,] grid = { { 5, 0, 2, 7 }, { 1, 3, 0, 4 }, { 6, 2, 8, 0 } };
    // grid times its transpose: every aisle against every aisle
    var product = new double[3, 3];
    for (var j = 0; j < 3; j++)
    {
        for (var k = 0; k < 3; k++)
        {
            for (var l = 0; l < 4; l++) product[j, k] += grid[j, l] * grid[k, l];
        }
    }
    var rows = product.GetLength(0);
    var cols = product.GetLength(1);
    Console.WriteLine($"product shape: {rows} x {cols}");
    Console.WriteLine($"product (0, 0): {product[0, 0]}");
    Console.WriteLine($"product (0, 1): {product[0, 1]}");
}

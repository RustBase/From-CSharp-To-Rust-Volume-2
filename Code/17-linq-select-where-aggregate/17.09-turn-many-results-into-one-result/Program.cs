// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.9.1
{
    string[] column = ["2", "1", "1", "3", "0"];
    string[] typed = ["2", "x", "3", ""];

    var quantities = column.Select(int.Parse).ToList();
    Console.WriteLine($"quantities: [{string.Join(", ", quantities)}]");
    try
    {
        var typedQuantities = typed.Select(ParseQuantity).ToList();
        Console.WriteLine($"typed quantities: {typedQuantities.Count}");
    }
    catch (FormatException error)
    {
        Console.WriteLine($"typed quantities: {error.Message}");
    }

    // Watch out: Select with a throwing lambda stops at the same place
    var parsed = 0;
    try
    {
        typed.Select(text => { parsed++; return ParseQuantity(text); })
            .ToList();
    }
    catch (FormatException) { }
    if (parsed != 2) throw new Exception("ParseQuantity ran twice");
    // Watch out: int.Parse skips spaces
    if (int.Parse(" 2 ") != 2) throw new Exception("int.Parse trims");
}

// Code 17.9.3
{
    string[] column = ["2", "1", "1", "3", "0"];
    string[] typed = ["2", "x", "3", ""];

    Console.WriteLine($"units in the column: {TotalUnits(column)}");
    Console.WriteLine($"units typed: {TotalUnits(typed)}");
}

static int ParseQuantity(string text) =>
    int.TryParse(text, out var quantity)
        ? quantity
        : throw new FormatException($"bad quantity '{text}'");

static string TotalUnits(string[] texts)
{
    var total = 0;
    foreach (var text in texts)
    {
        if (!int.TryParse(text, out var quantity))
            return $"bad quantity '{text}'";
        total += quantity;
    }
    return total.ToString();
}

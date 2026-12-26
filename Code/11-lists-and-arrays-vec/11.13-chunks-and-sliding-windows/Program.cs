// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.13.1
{
    List<int> fortnight = [4200, 8100, 6500, 12000, 3900, 7700, 9800,
                           5100, 7300, 6800, 11000, 4500, 8200, 9900];

    foreach (var (index, week) in fortnight.Chunk(7).Index())
        Console.WriteLine($"    week {index}: [{string.Join(", ", week)}]");

    // ten days logged so far: a full week, then three days
    var logged = fortnight.Take(10);
    foreach (var (index, week) in logged.Chunk(7).Index())
        Console.WriteLine($"    part {index}: {week.Length} days");

    // Watch out: each chunk is a new array, a copy
    var firstWeek = fortnight.Chunk(7).First();
    firstWeek[0] = 0;
    if (fortnight[0] != 4200) throw new Exception("a chunk is a copy");
    // Watch out: Chunk(0) throws
    try
    {
        fortnight.Chunk(0).ToList();
        throw new Exception("expected ArgumentOutOfRangeException");
    }
    catch (ArgumentOutOfRangeException) { }
}

// Code 11.13.3
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // each day with the next one
    foreach (var (index, (today, next)) in steps.Zip(steps.Skip(1)).Index())
        Console.WriteLine($"    change {index}: {today} -> {next}: {next - today}");
    // every run of three days, and its total
    for (var start = 0; start + 3 <= steps.Count; start++)
    {
        var total = steps[start] + steps[start + 1] + steps[start + 2];
        Console.WriteLine($"    days {start} to {start + 2}: {total}");
    }

    // Watch out: uint subtraction below zero wraps, even into a long
    uint monday = 8100, tuesday = 6500;
    long drop = tuesday - monday;
    if (drop != 4294965696) throw new Exception("uint subtraction wraps");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.3.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    string[] members = ["John Smith", "Mary", "Sam"];
    List<int> sam = [];

    Console.WriteLine($"days logged: {steps.Count}");
    Console.WriteLine($"members: {members.Length}");
    if (sam.Count == 0)
    {
        Console.WriteLine("Sam has no steps yet");
    }
    else
    {
        Console.WriteLine($"Sam has {sam.Count} days");
    }

    byte goalDays = 7;
    if (steps.Count == goalDays)
    {
        Console.WriteLine("a full week");
    }

    // Watch out: in C# Count - 1 on an empty list is -1
    if (sam.Count - 1 != -1) throw new Exception("minus one");
}

// Code 11.3.3
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    Console.WriteLine($"day 3: {steps[3]}");
    foreach (var day in new[] { 6, 10 })
    {
        if (day < steps.Count)
        {
            Console.WriteLine($"    day {day}: {steps[day]}");
        }
        else
        {
            Console.WriteLine($"    day {day}: no such day");
        }
    }
    var dayTen = steps.ElementAtOrDefault(10);
    Console.WriteLine($"day 10 or zero: {dayTen}");

    // Watch out: an index past the end throws
    try
    {
        _ = steps[10];
        throw new Exception("steps[10] should have thrown");
    }
    catch (ArgumentOutOfRangeException)
    {
    }
    try
    {
        int[] week = [.. steps];
        _ = week[10];
        throw new Exception("week[10] should have thrown");
    }
    catch (IndexOutOfRangeException)
    {
    }
}

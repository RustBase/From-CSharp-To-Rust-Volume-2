// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.6.1
{
    List<int> steps = [
        1000, 1200, 4200, 8100, 6500, 99999, 12000, 3900, 7700, 9800,
    ];

    var mistake = steps[5];
    steps.RemoveAt(5);
    Console.WriteLine($"removed mistaken day: {mistake}");
    var testRun = steps.GetRange(0, 2);
    steps.RemoveRange(0, 2);
    Console.WriteLine($"removed test run: [{string.Join(", ", testRun)}]");
    Console.WriteLine($"week: [{string.Join(", ", steps)}]");

    // Watch out: RemoveAt past the end throws
    try
    {
        List<int> two = [4200, 8100];
        two.RemoveAt(2);
        throw new Exception("RemoveAt should have thrown");
    }
    catch (ArgumentOutOfRangeException)
    {
    }
}

// Code 11.6.3
{
    List<int> active = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    var dropped = active.RemoveAll(day => day < 5000);
    Console.WriteLine($"active days: [{string.Join(", ", active)}]");
    Console.WriteLine($"dropped {dropped} rest days");
}

// Code 11.6.5
{
    List<int> recorded = [4200, 8100, 0, 0, 3900, 7700, 9800];
    Console.WriteLine($"recorded: [{string.Join(", ", recorded)}]");
    recorded.RemoveRange(2, 2);
    recorded.InsertRange(2, [6500, 12000]);
    Console.WriteLine($"corrected: [{string.Join(", ", recorded)}]");
}

// Code 11.6.7
{
    List<int> week = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    var weekend = week.GetRange(5, 2);
    week.RemoveRange(5, 2);
    Console.WriteLine($"working week: [{string.Join(", ", week)}]");
    Console.WriteLine($"weekend: [{string.Join(", ", weekend)}]");
    week.RemoveRange(3, week.Count - 3);
    Console.WriteLine($"first three: [{string.Join(", ", week)}]");
    week.Clear();
    Console.WriteLine($"after clear: {week.Count} days");

    // Watch out: RemoveRange past the end throws
    try
    {
        List<int> two = [4200, 8100];
        two.RemoveRange(0, 10);
        throw new Exception("RemoveRange should have thrown");
    }
    catch (ArgumentException)
    {
    }
}

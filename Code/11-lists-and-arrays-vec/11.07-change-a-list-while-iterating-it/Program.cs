// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.7.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    for (var index = steps.Count - 1; index >= 0; index--)
    {
        if (steps[index] < 5000)
        {
            Console.WriteLine($"    removing day {index}: {steps[index]}");
            steps.RemoveAt(index);
        }
    }
    Console.WriteLine($"active days: [{string.Join(", ", steps)}]");

    // Takeaway 1: Remove inside foreach throws InvalidOperationException
    try
    {
        List<int> week = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
        foreach (var day in week)
        {
            if (day < 5000)
            {
                week.Remove(day);
            }
        }
        throw new Exception("foreach should have thrown");
    }
    catch (InvalidOperationException)
    {
    }

    // Watch out: a forward loop that always moves on skips an item
    List<int> skipped = [4200, 3900, 8100];
    for (var index = 0; index < skipped.Count; index++)
    {
        if (skipped[index] < 5000)
        {
            skipped.RemoveAt(index);
        }
    }
    if (skipped.Count != 2 || skipped[0] != 3900) throw new Exception("skip");
}

// Code 11.7.3
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    for (var index = 0; index < steps.Count; index++)
    {
        steps[index] += 300;
    }
    Console.WriteLine($"with warm-up: [{string.Join(", ", steps)}]");
}

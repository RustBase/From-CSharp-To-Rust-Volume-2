// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.4.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    List<int> sam = [];

    Console.WriteLine($"first day: {steps.First()}");
    Console.WriteLine($"last day: {steps.Last()}");
    if (sam.Count > 0)
    {
        Console.WriteLine($"Sam's first day: {sam.First()}");
    }
    else
    {
        Console.WriteLine("Sam's first day: none yet");
    }
    var firstOrZero = sam.FirstOrDefault();
    Console.WriteLine($"Sam's first day or zero: {firstOrZero}");

    // Watch out: FirstOrDefault cannot tell an empty list from a 0
    List<int> restDay = [0];
    if (restDay.FirstOrDefault() != sam.FirstOrDefault())
        throw new Exception("both 0");
    // Watch out: First() on an empty list throws
    try
    {
        _ = sam.First();
        throw new Exception("First should have thrown");
    }
    catch (InvalidOperationException)
    {
    }
}

// Code 11.4.3
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    List<int> mary = [5000];

    Console.WriteLine($"last day: {steps[^1]}");
    Console.WriteLine($"day before last: {steps[^2]}");
    if (mary.Count >= 2)
    {
        Console.WriteLine($"Mary's day before last: {mary[^2]}");
    }
    else
    {
        Console.WriteLine("Mary's day before last: none");
    }

    // Watch out: ^2 on a one-day list throws
    try
    {
        _ = mary[^2];
        throw new Exception("mary[^2] should have thrown");
    }
    catch (ArgumentOutOfRangeException)
    {
    }
    // Watch out: ^0 is past the end
    try
    {
        _ = steps[^0];
        throw new Exception("steps[^0] should have thrown");
    }
    catch (ArgumentOutOfRangeException)
    {
    }
}

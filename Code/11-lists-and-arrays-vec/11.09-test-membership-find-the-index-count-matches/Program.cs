// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.9.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    var hasBigDay = steps.Contains(12000);
    Console.WriteLine($"12000-step day: {(hasBigDay ? "yes" : "no")}");

    // IndexOf and FindIndex answer -1 when nothing matches
    var bigDay = steps.IndexOf(12000);
    if (bigDay != -1)
        Console.WriteLine($"first 12000-step day: index {bigDay}");
    var firstOver = steps.FindIndex(day => day > 8000);
    if (firstOver != -1)
        Console.WriteLine($"first day over 8000: index {firstOver}");
    if (steps.IndexOf(20000) == -1)
        Console.WriteLine("20000-step day: none");

    // Watch out: -1 used as an index throws
    try
    {
        _ = steps[steps.IndexOf(20000)];
        throw new Exception("expected ArgumentOutOfRangeException");
    }
    catch (ArgumentOutOfRangeException) { }
    // Watch out: LastIndexOf finds the last match
    List<int> glitch = [4200, 4200, 8100];
    if (glitch.IndexOf(4200) != 0 || glitch.LastIndexOf(4200) != 1)
        throw new Exception("first and last match");
}

// Code 11.9.3
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    var over = steps.Count(day => day > 8000);
    Console.WriteLine($"days over 8000: {over}");

    if (over != 3) throw new Exception("three days over 8000");
}

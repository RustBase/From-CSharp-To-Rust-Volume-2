// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.9.1
{
    List<(string Name, int Time, int Age)> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    // Find and FirstOrDefault return default, (null, 0, 0), for no match
    var fast = results.Find(runner => runner.Time < 2700);
    if (fast.Name is not null)
        Console.WriteLine($"under 2700 s: {fast.Name} ({fast.Time} s)");
    else
        Console.WriteLine("under 2700 s: nobody");
    var quick = results.FirstOrDefault(runner => runner.Time < 2400);
    if (quick.Name is not null)
        Console.WriteLine($"under 2400 s: {quick.Name} ({quick.Time} s)");
    else
        Console.WriteLine("under 2400 s: nobody");

    // Watch out: the default tuple has a null Name and a Time of 0,
    // and reading its Name compiles with no nullable warning
    var nobody = results.Find(runner => runner.Time < 2400);
    if (nobody.Time != 0 || nobody.Age != 0) throw new Exception("(null, 0, 0)");
    try
    {
        var length = nobody.Name.Length;
        throw new Exception($"Name of the default tuple should throw, got {length}");
    }
    catch (NullReferenceException) { }
}

// Code 16.9.3
{
    List<(string Name, int Time, int Age)> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    var first = results.FindIndex(runner => runner.Time > 3000);
    if (first >= 0) Console.WriteLine($"first over 3000 s: index {first}");
    else Console.WriteLine("first over 3000 s: none");
    // FindLastIndex searches from the end and counts from the front
    var last = results.FindLastIndex(runner => runner.Time > 3000);
    if (last >= 0) Console.WriteLine($"last over 3000 s: index {last}");
    else Console.WriteLine("last over 3000 s: none");
    var slow = results.FindIndex(runner => runner.Time > 3600);
    if (slow >= 0) Console.WriteLine($"first over 3600 s: index {slow}");
    else Console.WriteLine("first over 3600 s: none");

    // Watch out: -1 used as an index throws
    try
    {
        var runner = results[slow];
        throw new Exception($"results[-1] should throw, got {runner.Name}");
    }
    catch (ArgumentOutOfRangeException) { }
}

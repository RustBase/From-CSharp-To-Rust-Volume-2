// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.1.1
{
    List<int> times = [3012, 2655, 3012, 2710, 2899];

    // a new sorted list; times keeps its order
    var fastestFirst = times.Order().ToList();
    Console.WriteLine($"fastest first: [{string.Join(", ", fastestFirst)}]");
    Console.WriteLine($"desk order: [{string.Join(", ", times)}]");
    // sort the list itself
    times.Sort();
    Console.WriteLine($"sorted in place: [{string.Join(", ", times)}]");

    // OrderBy(time => time) gives the same list as Order()
    if (!times.OrderBy(time => time).SequenceEqual(fastestFirst))
        throw new Exception("OrderBy matches Order");
    // Array.Sort sorts an array in place
    int[] week = [3012, 2655, 2710];
    Array.Sort(week);
    if (!week.SequenceEqual([2655, 2710, 3012])) throw new Exception("Array.Sort");
}

// Code 16.1.3
{
    List<int> times = [3012, 2655, 3012, 2710, 2899];

    // a new list, largest first
    var slowestFirst = times.OrderByDescending(time => time).ToList();
    Console.WriteLine($"slowest first: [{string.Join(", ", slowestFirst)}]");
    // in place, with the two sides of the comparison swapped
    var byCompare = times.ToList();
    byCompare.Sort((left, right) => right.CompareTo(left));
    Console.WriteLine($"swapped compare: [{string.Join(", ", byCompare)}]");

    // Watch out: with ties, OrderBy then Reverse is not OrderByDescending
    List<(string Name, int Time)> results =
    [
        ("John Smith", 3012), ("Mary", 2655), ("Sam", 3012),
        ("Kim", 2710), ("Alex", 2899),
    ];
    var descending = results.OrderByDescending(runner => runner.Time).ToList();
    if (descending[0].Name != "John Smith" || descending[1].Name != "Sam")
        throw new Exception("OrderByDescending keeps John Smith first");
    var reversed = results.OrderBy(runner => runner.Time).Reverse().ToList();
    if (reversed[0].Name != "Sam" || reversed[1].Name != "John Smith")
        throw new Exception("Reverse puts Sam first");
}

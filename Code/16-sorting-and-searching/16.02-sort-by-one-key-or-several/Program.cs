// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.2.1
{
    List<(string Name, int Time, int Age)> results =
    [
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // one key: the name, compared by character code
    var byName = results.OrderBy(runner => runner.Name, StringComparer.Ordinal)
        .ToList();
    Console.WriteLine("by name:");
    foreach (var (index, (name, time, _)) in byName.Index())
        Console.WriteLine($"    {index}: {name} {time}");

    // Watch out: a second OrderBy replaces the first as the main key
    var twoOrderBys = results.OrderBy(runner => runner.Time)
        .OrderBy(runner => runner.Name, StringComparer.Ordinal).ToList();
    if (!twoOrderBys.SequenceEqual(byName)) throw new Exception("last OrderBy wins");
}

// Code 16.2.3
{
    List<(string Name, int Time, int Age)> results =
    [
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // time first, then the name on a tie
    var byTime = results.OrderBy(runner => runner.Time)
        .ThenBy(runner => runner.Name, StringComparer.Ordinal).ToList();
    Console.WriteLine("by time, then name:");
    foreach (var (index, (name, time, _)) in byTime.Index())
        Console.WriteLine($"    {index}: {name} {time}");

    // a tuple key in OrderBy gives the same order as OrderBy then ThenBy
    var byTupleKey = results.OrderBy(runner => (runner.Time, runner.Name)).ToList();
    if (!byTupleKey.SequenceEqual(byTime)) throw new Exception("tuple key");
    // Watch out: without a tie-breaker, OrderBy keeps the input order of the tie
    var timeOnly = results.OrderBy(runner => runner.Time).ToList();
    if (timeOnly[3].Name != "John Smith" || timeOnly[4].Name != "Sam")
        throw new Exception("OrderBy keeps John Smith before Sam");
}

// Code 16.2.5
{
    List<(string Name, int Time, int Age)> results =
    [
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // slowest first, then the youngest runner on a tie
    var slowest = results.OrderByDescending(runner => runner.Time)
        .ThenBy(runner => runner.Age).ToList();
    Console.WriteLine("slowest first, then youngest:");
    foreach (var (index, (name, time, age)) in slowest.Index())
        Console.WriteLine($"    {index}: {name} {time} (age {age})");
}

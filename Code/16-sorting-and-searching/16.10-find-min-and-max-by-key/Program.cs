// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.10.1
{
    List<(string Name, int Time, int Age)> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    var fastest = results.MinBy(runner => runner.Time);
    Console.WriteLine($"fastest: {fastest.Name} ({fastest.Time} s)");
    var oldest = results.MaxBy(runner => runner.Age);
    Console.WriteLine($"oldest: {oldest.Name} ({oldest.Age})");
    // MaxBy keeps the first of a tie
    var slowest = results.MaxBy(runner => runner.Time);
    Console.WriteLine($"slowest: {slowest.Name} ({slowest.Time} s)");

    // Watch out: on a tie, MinBy keeps the first too
    List<(string Name, int Time, int Age)> sameAge =
        [("John Smith", 3012, 34), ("Sam", 3012, 34)];
    if (sameAge.MinBy(runner => runner.Age).Name != "John Smith")
        throw new Exception("MinBy keeps the first of equal minima");
    // Watch out: MinBy on an empty list of value tuples throws
    List<(string Name, int Time, int Age)> noRunners = [];
    try
    {
        var none = noRunners.MinBy(runner => runner.Time);
        throw new Exception($"MinBy on no tuples should throw, got {none}");
    }
    catch (InvalidOperationException) { }
    // for a reference type, MinBy on an empty list returns null
    List<string> noNames = [];
    if (noNames.MinBy(name => name.Length) is not null)
        throw new Exception("MinBy returns null for no strings");
}

// Code 16.10.3
{
    double[] paces = [4.52, 4.43, double.NaN, 5.02];

    // NaN marks a runner who did not finish; leave it out
    List<double> finished = [];
    foreach (var pace in paces)
    {
        if (!double.IsNaN(pace)) finished.Add(pace);
    }
    Console.WriteLine($"fastest pace: {finished.Min()}");
    Console.WriteLine($"slowest pace: {finished.Max()}");

    // Watch out: CompareTo puts NaN first, so Min with the NaN returns NaN
    if (!double.IsNaN(paces.Min())) throw new Exception("Min returns NaN");
    if (paces.Max() != 5.02) throw new Exception("Max skips NaN");
}

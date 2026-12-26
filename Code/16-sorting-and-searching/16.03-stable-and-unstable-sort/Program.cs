// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.3.1
{
    List<(string Name, int Time, int Age)> results =
    [
        ("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
        ("Kim", 2710, 52), ("Alex", 2899, 38),
    ];

    // OrderBy is stable: John Smith stays ahead of Sam
    var byTime = results.OrderBy(runner => runner.Time).ToList();
    Console.WriteLine("by time:");
    foreach (var (index, (name, time, _)) in byTime.Index())
        Console.WriteLine($"    {index}: {name} {time}");
    // sort by age first; the sort by time keeps that order for the tie
    var byAge = results.OrderBy(runner => runner.Age)
        .OrderBy(runner => runner.Time).ToList();
    Console.WriteLine($"tie after an age sort: {byAge[3].Name}, {byAge[4].Name}");

    // the two passes equal OrderBy(Time).ThenBy(Age)
    var thenBy = results.OrderBy(runner => runner.Time)
        .ThenBy(runner => runner.Age);
    if (!byAge.SequenceEqual(thenBy)) throw new Exception("two passes match ThenBy");
    // Watch out: with five items, List<T>.Sort happens to keep the tie order
    var fewSorted = results.ToList();
    fewSorted.Sort((left, right) => left.Time.CompareTo(right.Time));
    if (!fewSorted.SequenceEqual(byTime)) throw new Exception("small list");
    // Watch out: with 40 entries in 3 waves, List<T>.Sort moves ties on this run
    var entries = new List<(int Wave, int Bib)>();
    for (var bib = 0; bib < 40; bib++)
        entries.Add((bib % 3, bib));
    var stableEntries = entries.OrderBy(entry => entry.Wave).ToList();
    var unstableEntries = entries.ToList();
    unstableEntries.Sort((left, right) => left.Wave.CompareTo(right.Wave));
    if (unstableEntries.SequenceEqual(stableEntries))
        throw new Exception("List<T>.Sort reorders ties here");
    if (stableEntries[0] != (0, 0) || stableEntries[1] != (0, 3))
        throw new Exception("OrderBy keeps input order in a wave");
}

// Code 16.3.3
{
    int[] times = [3012, 2655, 3012, 2710, 2899];

    // two equal numbers cannot be told apart, so stability buys nothing
    Array.Sort(times);
    Console.WriteLine($"times: [{string.Join(", ", times)}]");
}

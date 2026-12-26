// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.6.1
{
    var points = new Dictionary<string, int>
    {
        ["John Smith"] = 40, ["Mary"] = 55, ["Sam"] = 40,
        ["Kim"] = 25, ["Alex"] = 55,
    };

    // a new ordered sequence of the pairs; the dictionary stays as it is
    var table = points.OrderByDescending(pair => pair.Value)
        .ThenBy(pair => pair.Key, StringComparer.Ordinal).ToList();
    Console.WriteLine("season points:");
    foreach (var (index, (name, score)) in table.Index())
        Console.WriteLine($"    {index}: {score} {name}");

    // the dictionary itself is unchanged
    if (points.Count != 5 || points["Mary"] != 55)
        throw new Exception("the dictionary is unchanged");
    // Watch out: after a removal, the next key added takes the freed slot
    var reused = new Dictionary<string, int>(points);
    reused.Remove("John Smith");
    reused["John Smith"] = 10;
    if (reused.Keys.First() != "John Smith") throw new Exception("John Smith takes the slot");
}

// Code 16.6.3
{
    var points = new Dictionary<string, int>
    {
        ["John Smith"] = 40, ["Mary"] = 55, ["Sam"] = 40,
        ["Kim"] = 25, ["Alex"] = 55,
    };

    // ToList copies the pairs, so the dictionary may change afterward
    var table = points.OrderByDescending(pair => pair.Value)
        .ThenBy(pair => pair.Key, StringComparer.Ordinal).ToList();
    points["Sam"] = 60;
    Console.WriteLine($"leader: {table[0].Key} {table[0].Value}");
    Console.WriteLine($"Sam now: {points["Sam"]}");
}

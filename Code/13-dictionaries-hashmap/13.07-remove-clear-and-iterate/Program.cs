// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.7.1
{
    var stock = new Dictionary<string, int>
    {
        ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
    };

    foreach (var (item, count) in stock)
    {
        if (count == 0)
            stock.Remove(item);
    }
    Console.WriteLine($"sold-out items removed, {stock.Count} left");
    if (!stock.Remove("kiwis"))
        Console.WriteLine("kiwis: nothing to remove");
    if (stock.Remove("pears", out var pears))
        Console.WriteLine($"pears removed (had {pears}), {stock.Count} left");
    stock.Clear();
    var state = stock.Count == 0 ? "empty" : "not empty";
    Console.WriteLine($"closed: {stock.Count} left, {state}");

    // Watch out: Clear keeps the storage
    var again = new Dictionary<string, int> { ["apples"] = 12, ["pears"] = 7 };
    var capacityBefore = again.EnsureCapacity(0);
    again.Clear();
    if (again.Count != 0 || again.EnsureCapacity(0) != capacityBefore)
        throw new Exception("Clear keeps the capacity");
}

// Code 13.7.3
{
    var stock = new Dictionary<string, int>
    {
        ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
    };
    List<string> items = [];
    foreach (var item in stock.Keys)
        items.Add(item);
    items.Sort(StringComparer.Ordinal);
    Console.WriteLine($"items: {string.Join(", ", items)}");
    var total = 0;
    foreach (var count in stock.Values)
        total += count;
    Console.WriteLine($"total kilos: {total}");
}

// Code 13.7.5
{
    var stock = new Dictionary<string, int>
    {
        ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
    };
    foreach (var item in stock.Keys)
        stock[item] += 5;
    List<(string, int)> pairs = [];
    foreach (var (item, count) in stock)
        pairs.Add((item, count));
    pairs.Sort();
    Console.WriteLine("after restocking:");
    foreach (var (item, count) in pairs)
        Console.WriteLine($"    {item}: {count}");

    // Watch out: adding a key while walking the dictionary throws
    try
    {
        foreach (var item in stock.Keys)
            stock[item + " (organic)"] = 0;
        throw new Exception("adding during foreach should have thrown");
    }
    catch (InvalidOperationException) { }
}

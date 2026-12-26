// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

using System.Runtime.InteropServices;

// Code 13.5.1
{
    var stock = new Dictionary<string, int>
    {
        ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
    };

    stock.TryAdd("kiwis", 4);
    stock.TryAdd("plums", 10);
    ref var apples = ref CollectionsMarshal.GetValueRefOrAddDefault(
        stock, "apples", out _);
    apples += 6;
    if (stock.TryGetValue("pears", out var pears))
        stock["pears"] = pears + 5;
    else
        stock["pears"] = 5;

    foreach (var item in new[] { "apples", "kiwis", "pears", "plums" })
        Console.WriteLine($"    {item}: {stock[item]}");

    // Watch out: += through the indexer throws for a missing key
    try
    {
        stock["figs"] += 1;
        throw new Exception("the indexer should have thrown");
    }
    catch (KeyNotFoundException) { }
    // Watch out: TryAdd evaluates its value even when the key is there
    var built = 0;
    stock.TryAdd("apples", ++built);
    if (built != 1 || stock["apples"] != 18)
        throw new Exception("TryAdd evaluates its argument");
}

// Code 13.5.3
{
    List<(string Aisle, int Crates)> restock =
        [("fruit", 3), ("veg", 2), ("fruit", 4)];
    var shelves = new Dictionary<string, int>();
    foreach (var (aisle, crates) in restock)
        shelves[aisle] = shelves.GetValueOrDefault(aisle) + crates;
    foreach (var aisle in new[] { "fruit", "veg", "bakery" })
    {
        var crates = shelves.GetValueOrDefault(aisle);
        Console.WriteLine($"    {aisle}: {crates} crates");
    }
    Console.WriteLine($"aisles stored: {shelves.Count}");

    // Takeaway 6: GetValueRefOrAddDefault stores default(int)
    _ = CollectionsMarshal.GetValueRefOrAddDefault(shelves, "bakery", out var had);
    if (had || shelves["bakery"] != 0 || shelves.Count != 3)
        throw new Exception("GetValueRefOrAddDefault adds the default");
}

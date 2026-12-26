// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.1.1
{
    var stock = new Dictionary<string, int>
    {
        ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
    };
    foreach (var item in new[] { "apples", "pears", "plums" })
        Console.WriteLine($"    {item}: {stock[item]}");
    Console.WriteLine($"items listed: {stock.Count}");

    var delivered = new Dictionary<string, int>();
    delivered.Add("apples", 12);
    delivered.Add("pears", 7);
    Console.WriteLine($"items delivered: {delivered.Count}");

    // Watch out: the indexer initializer keeps the last value
    var twice = new Dictionary<string, int> { ["apples"] = 12, ["apples"] = 5 };
    if (twice.Count != 1 || twice["apples"] != 5)
        throw new Exception("the indexer initializer keeps the last value");
    // Watch out: the { key, value } initializer calls Add, which throws
    try
    {
        _ = new Dictionary<string, int> { { "apples", 12 }, { "apples", 5 } };
        throw new Exception("Add should have thrown");
    }
    catch (ArgumentException) { }
    // Watch out: with no removals, a Dictionary enumerates in insertion order
    if (!stock.Keys.SequenceEqual(["apples", "pears", "plums"]))
        throw new Exception("insertion order");
}

// Code 13.1.3
{
    List<(string Item, int Cents)> pairs = [("apples", 120), ("pears", 150)];
    var prices = pairs.ToDictionary();
    foreach (var item in new[] { "apples", "pears" })
        Console.WriteLine($"    {item}: {prices[item]} cents");

    List<string> items = ["apples", "pears"];
    List<int> cents = [120, 150];
    var zipped = items.Zip(cents).ToDictionary();
    var same = zipped.Count == prices.Count && !zipped.Except(prices).Any()
        ? "yes" : "no";
    Console.WriteLine($"two lists give the same map: {same}");

    // Watch out: ToDictionary throws on a repeated key
    try
    {
        _ = new List<(string, int)> { ("apples", 120), ("apples", 99) }
            .ToDictionary();
        throw new Exception("ToDictionary should have thrown");
    }
    catch (ArgumentException) { }
    // Watch out: Zip stops at the end of the shorter list
    List<string> threeItems = ["apples", "pears", "plums"];
    var shortMap = threeItems.Zip(cents).ToDictionary();
    if (shortMap.Count != 2 || shortMap.ContainsKey("plums"))
        throw new Exception("Zip stops at the shorter list");
}

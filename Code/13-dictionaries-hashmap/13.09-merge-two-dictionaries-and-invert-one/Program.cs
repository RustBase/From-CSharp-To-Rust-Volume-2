// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.9.1
{
    var morning = new Dictionary<string, int> { ["apples"] = 12, ["pears"] = 7 };
    var afternoon = new Dictionary<string, int> { ["pears"] = 5, ["plums"] = 4 };

    var latest = new Dictionary<string, int>(morning);
    var total = new Dictionary<string, int>(morning);
    var first = new Dictionary<string, int>(morning);
    foreach (var (item, kilos) in afternoon)
    {
        // the later value wins
        latest[item] = kilos;
        // the two values are added
        total[item] = total.GetValueOrDefault(item) + kilos;
        // TryAdd does nothing when the key is there
        first.TryAdd(item, kilos);
    }
    foreach (var item in new[] { "apples", "pears", "plums" })
        Console.WriteLine($"    {item}: latest {latest[item]}, "
            + $"total {total[item]}, first {first[item]}");

    // Watch out: Concat and ToDictionary throw on the repeated key
    var threw = false;
    try { morning.Concat(afternoon).ToDictionary(pair => pair.Key, pair => pair.Value); }
    catch (ArgumentException) { threw = true; }
    if (!threw) throw new Exception("ToDictionary should throw");
    if (morning["pears"] != 7) throw new Exception("morning unchanged");
}

// Code 13.9.3
{
    var prices = new Dictionary<string, int>
    {
        ["apples"] = 120, ["pears"] = 150, ["plums"] = 90,
    };

    // swap each pair: the old value becomes the key
    var byPrice = new Dictionary<int, string>();
    foreach (var (item, price) in prices)
        byPrice[price] = item;
    Console.WriteLine($"150 cents buys: {byPrice[150]}");
    foreach (var price in new[] { 90, 120, 150 })
        Console.WriteLine($"    {price} cents: {byPrice[price]}");

    // Watch out: ToDictionary throws when two keys share a value
    prices["kiwis"] = 120;
    var threw = false;
    try { prices.ToDictionary(pair => pair.Value, pair => pair.Key); }
    catch (ArgumentException) { threw = true; }
    if (!threw) throw new Exception("ToDictionary should throw");
}

// Code 13.9.5
{
    var prices = new Dictionary<string, int>
    {
        ["apples"] = 120, ["pears"] = 150, ["plums"] = 90, ["kiwis"] = 120,
    };

    // each price gets a list, created the first time it is seen
    var itemsAt = new Dictionary<int, List<string>>();
    foreach (var (item, price) in prices)
    {
        if (!itemsAt.TryGetValue(price, out var items))
        {
            items = [];
            itemsAt[price] = items;
        }
        items.Add(item);
    }
    foreach (var price in new[] { 90, 120, 150 })
    {
        var items = itemsAt[price];
        items.Sort(StringComparer.Ordinal);
        Console.WriteLine($"    {price} cents: {string.Join(", ", items)}");
    }
}

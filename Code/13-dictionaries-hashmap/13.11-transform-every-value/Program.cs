// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.11.1
{
    var prices = new Dictionary<string, int>
    {
        ["apples"] = 120, ["pears"] = 150, ["plums"] = 90,
    };

    // a new dictionary with the same keys; prices is only read
    var raised = new Dictionary<string, int>();
    foreach (var (item, price) in prices)
        raised[item] = price * 110 / 100;
    foreach (var item in new[] { "apples", "pears", "plums" })
        Console.WriteLine($"    {item}: was {prices[item]}, now {raised[item]}");

    // ToDictionary builds the same map
    var again = prices.ToDictionary(pair => pair.Key, pair => pair.Value * 110 / 100);
    if (again["plums"] != raised["plums"]) throw new Exception("ToDictionary");
    // Watch out: keys that become equal make ToDictionary throw
    var typed = new Dictionary<string, int> { ["plums"] = 1, ["PLUMS"] = 2 };
    var threw = false;
    try
    {
        typed.ToDictionary(
            pair => pair.Key.ToLowerInvariant(), pair => pair.Value);
    }
    catch (ArgumentException) { threw = true; }
    if (!threw) throw new Exception("ToDictionary should throw");
}

// Code 13.11.3
{
    var prices = new Dictionary<string, int>
    {
        ["apples"] = 120, ["pears"] = 150, ["plums"] = 90,
    };

    // overwriting an existing key while walking the keys is allowed
    foreach (var item in prices.Keys)
        prices[item] = prices[item] * 110 / 100;
    foreach (var item in new[] { "apples", "pears", "plums" })
        Console.WriteLine($"    {item}: {prices[item]}");

    // Watch out: adding a key while walking the keys throws
    var threw = false;
    try
    {
        foreach (var item in prices.Keys)
            prices[item + " (old)"] = 0;
    }
    catch (InvalidOperationException) { threw = true; }
    if (!threw) throw new Exception("adding during the walk should throw");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.3.1
{
    var stock = new Dictionary<string, int>
    {
        ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
    };

    foreach (var item in new[] { "pears", "kiwis" })
    {
        if (stock.TryGetValue(item, out var count))
            Console.WriteLine($"    {item}: {count} in stock");
        else
            Console.WriteLine($"    {item}: not stocked");
    }
    foreach (var item in new[] { "plums", "kiwis" })
    {
        var listed = stock.ContainsKey(item) ? "listed" : "not listed";
        Console.WriteLine($"    {item}: {listed}");
    }
    Console.WriteLine($"pears: {stock["pears"]}");

    // Watch out: the indexer throws KeyNotFoundException, naming the key
    try
    {
        _ = stock["kiwis"];
        throw new Exception("the indexer should have thrown");
    }
    catch (KeyNotFoundException exception)
    {
        if (exception.Message != "The given key 'kiwis' was not present in the dictionary.")
            throw new Exception("the message names the key");
    }
}

// Code 13.3.3
{
    var stock = new Dictionary<string, int>
    {
        ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
    };
    var pears = stock.GetValueOrDefault("pears");
    var kiwis = stock.GetValueOrDefault("kiwis");
    var kiwisOrFive = stock.GetValueOrDefault("kiwis", 5);
    Console.WriteLine($"pears: {pears}");
    Console.WriteLine($"kiwis: {kiwis}");
    Console.WriteLine($"kiwis (fallback 5): {kiwisOrFive}");

    var suppliers = new Dictionary<string, string>
    {
        ["apples"] = "Orchard", ["pears"] = "Orchard",
    };
    var supplier = suppliers.GetValueOrDefault("kiwis", "unknown");
    Console.WriteLine($"kiwis supplier: {supplier}");

    // Takeaway 6: with no fallback, a missing string value is null
    if (suppliers.GetValueOrDefault("kiwis") is not null)
        throw new Exception("default(string) is null");
    // Takeaway 7: a lookup with a default adds nothing
    if (stock.Count != 3 || stock.ContainsKey("kiwis"))
        throw new Exception("GetValueOrDefault adds nothing");
}

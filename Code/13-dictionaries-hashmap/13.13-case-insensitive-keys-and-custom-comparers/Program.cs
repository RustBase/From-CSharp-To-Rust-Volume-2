// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.13.1
{
    var stock = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase)
    {
        ["Apples"] = 12,
        ["pears"] = 7,
        ["Plums"] = 0,
    };
    foreach (var name in new[] { "apples", "Apples", "APPLES" })
        Console.WriteLine($"    {name}: {stock[name]}");
    // the comparer finds the existing entry
    stock["APPLES"] = 15;
    Console.WriteLine($"after restocking APPLES: {stock["apples"]}");
    if (stock.TryGetValue("Kiwis", out var kiwis))
        Console.WriteLine($"Kiwis: {kiwis}");
    else
        Console.WriteLine("Kiwis: not stocked");

    if (stock.Count != 3) throw new Exception("three entries");
    // Watch out: OrdinalIgnoreCase keeps the Kelvin sign and k apart
    var kelvin = StringComparer.OrdinalIgnoreCase.Equals("\u212A", "k");
    if (kelvin) throw new Exception("Kelvin sign should differ from k");
    if (!StringComparer.OrdinalIgnoreCase.Equals("\u00C9", "\u00E9"))
        throw new Exception("E acute should match");
}

// Code 13.13.3
{
    (string, int)[] typed =
        [("Apples", 12), ("pears", 7), ("Plums", 0), ("APPLES", 15)];
    var stock = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase);
    foreach (var (name, kilos) in typed)
        stock[name] = kilos;
    // the key keeps the spelling first used
    var sorted = stock.OrderBy(pair => pair.Key, StringComparer.OrdinalIgnoreCase);
    foreach (var (name, kilos) in sorted)
        Console.WriteLine($"    {name}: {kilos}");
}

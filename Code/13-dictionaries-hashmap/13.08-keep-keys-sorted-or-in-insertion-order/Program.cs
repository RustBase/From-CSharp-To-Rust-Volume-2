// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.8.1
{
    var stock = new SortedDictionary<string, int>(StringComparer.Ordinal)
    {
        ["pears"] = 7,
        ["plums"] = 0,
        ["apples"] = 12,
    };
    stock["kiwis"] = 9;
    // the tree walks its keys in order, with no sort step
    foreach (var (item, count) in stock)
        Console.WriteLine($"    {item}: {count}");
    var (firstItem, firstCount) = stock.First();
    Console.WriteLine($"first: {firstItem} {firstCount}");
    var (lastItem, lastCount) = stock.Last();
    Console.WriteLine($"last: {lastItem} {lastCount}");

    // Takeaway 2: First on an empty dictionary throws
    var empty = new SortedDictionary<string, int>(StringComparer.Ordinal);
    var threw = false;
    try { empty.First(); } catch (InvalidOperationException) { threw = true; }
    if (!threw) throw new Exception("First on empty should throw");
    // Watch out: Ordinal puts capitals before lowercase, as Rust does
    var mixed = new SortedDictionary<string, int>(StringComparer.Ordinal)
    {
        ["apples"] = 1, ["Zucchini"] = 2, ["Apples"] = 3,
    };
    if (string.Join(",", mixed.Keys) != "Apples,Zucchini,apples")
        throw new Exception("ordinal order");
}

// Code 13.8.3
{
    var deliveries = new OrderedDictionary<string, int>();
    deliveries.Add("pears", 7);
    deliveries.Add("apples", 12);
    deliveries.Add("plums", 0);
    deliveries.Add("kiwis", 9);
    // a second count for pears keeps its first position
    deliveries["pears"] = 9;
    foreach (var (item, kilos) in deliveries)
        Console.WriteLine($"    {item}: {kilos}");
    var (firstItem, firstKilos) = deliveries.GetAt(0);
    Console.WriteLine($"first delivery: {firstItem} {firstKilos}");
    Console.WriteLine($"plums is at index {deliveries.IndexOf("plums")}");

    // Takeaway 6: GetAt past the end throws, IndexOf of a missing key is -1
    var threw = false;
    try { deliveries.GetAt(99); }
    catch (ArgumentOutOfRangeException) { threw = true; }
    if (!threw) throw new Exception("GetAt(99) should throw");
    if (deliveries.IndexOf("figs") != -1) throw new Exception("IndexOf -1");
    // Watch out: two OrderedDictionary objects compare by reference
    var one = new OrderedDictionary<string, int> { ["apples"] = 12 };
    var two = new OrderedDictionary<string, int> { ["apples"] = 12 };
    if (one.Equals(two)) throw new Exception("reference equality only");
}

// Code 13.8.5
{
    var deliveries = new OrderedDictionary<string, int>
    {
        ["pears"] = 9, ["apples"] = 12, ["plums"] = 0, ["kiwis"] = 9,
    };

    // every later entry moves up one place
    var shifted = new OrderedDictionary<string, int>(deliveries);
    shifted.Remove("pears");
    Console.WriteLine($"order kept: {string.Join(", ", shifted.Keys)}");
    // no swap removal in C#: move the last entry into the hole by hand
    var swapped = new OrderedDictionary<string, int>(deliveries);
    var hole = swapped.IndexOf("pears");
    var last = swapped.GetAt(swapped.Count - 1);
    swapped.RemoveAt(swapped.Count - 1);
    swapped.SetAt(hole, last.Key, last.Value);
    Console.WriteLine($"last moved in: {string.Join(", ", swapped.Keys)}");
}

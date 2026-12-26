// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.6.1
{
    var sales = "apples pears apples plums apples pears";
    var counts = sales.Split(' ').CountBy(item => item).ToDictionary();

    List<string> items = [.. counts.Keys];
    items.Sort(StringComparer.Ordinal);
    foreach (var item in items)
        Console.WriteLine($"    {item}: {counts[item]}");
    Console.WriteLine($"different items: {counts.Count}");

    // Takeaway 2: the loop form before .NET 9 counts the same
    var byLoop = new Dictionary<string, int>();
    foreach (var item in sales.Split(' '))
        byLoop[item] = byLoop.GetValueOrDefault(item) + 1;
    if (byLoop.Count != 3 || byLoop["apples"] != 3 || byLoop["plums"] != 1)
        throw new Exception("the loop counts the same");
    // Watch out: ++ through the indexer throws on the first sight of an item
    try
    {
        var broken = new Dictionary<string, int>();
        foreach (var item in sales.Split(' '))
            broken[item]++;
        throw new Exception("the indexer should have thrown");
    }
    catch (KeyNotFoundException) { }
    // Watch out: CountBy yields the items in the order they first appear
    var firstSeen = "pears apples pears".Split(' ').CountBy(item => item);
    if (!firstSeen.Select(pair => pair.Key).SequenceEqual(["pears", "apples"]))
        throw new Exception("CountBy keeps first-seen order");
}

// Code 13.6.3
{
    List<(string Item, int Kilos)> sales = [
        ("apples", 2), ("pears", 1), ("apples", 3),
        ("plums", 1), ("apples", 1), ("pears", 2),
    ];
    var groups = sales.GroupBy(sale => sale.Item, sale => sale.Kilos)
        .ToDictionary(group => group.Key, group => group.ToList());

    List<string> items = [.. groups.Keys];
    items.Sort(StringComparer.Ordinal);
    foreach (var item in items)
        Console.WriteLine($"    {item}: [{string.Join(", ", groups[item])}]");

    // Takeaway 5: inside each group, the values keep the order they came in
    if (!groups["apples"].SequenceEqual([2, 3, 1]))
        throw new Exception("GroupBy keeps the order inside a group");
    // Watch out: GroupBy yields the groups in the order their keys first appear
    if (!groups.Keys.SequenceEqual(["apples", "pears", "plums"]))
        throw new Exception("GroupBy keeps first-seen order of keys");
    // Watch out: Add through the indexer throws for a key with no list yet
    try
    {
        var empty = new Dictionary<string, List<int>>();
        empty["apples"].Add(2);
        throw new Exception("the indexer should have thrown");
    }
    catch (KeyNotFoundException) { }
}

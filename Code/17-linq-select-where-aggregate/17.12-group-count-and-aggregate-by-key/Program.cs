// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.12.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var bought = orders.GroupBy(order => order.Customer,
        order => order.Product);
    Console.WriteLine("purchases per customer:");
    foreach (var group in bought)
    {
        Console.WriteLine($"    {group.Key} bought {string.Join(", ", group)}");
    }

    // Watch out: GroupBy gives the keys in first-seen order
    var firstSeen = orders.GroupBy(order => order.Product)
        .Select(group => group.Key);
    if (string.Join(", ", firstSeen) != "tea, coffee, mug, filter")
        throw new Exception("GroupBy keeps first-seen order");
}

// Code 17.12.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var linesPerProduct = orders.CountBy(order => order.Product)
        .OrderBy(pair => pair.Key, StringComparer.Ordinal);
    Console.WriteLine("lines per product:");
    foreach (var (product, count) in linesPerProduct)
    {
        Console.WriteLine($"    lines of {product}: {count}");
    }
    var spent = orders.AggregateBy(order => order.Customer, 0,
            (total, order) => total + order.Quantity * order.UnitPrice)
        .OrderBy(pair => pair.Key, StringComparer.Ordinal);
    Console.WriteLine("spent per customer:");
    foreach (var (customer, total) in spent)
    {
        Console.WriteLine($"    {customer} spent {total}");
    }

    // Watch out: CountBy keeps first-seen order too
    var counted = orders.CountBy(order => order.Product).Select(pair => pair.Key);
    if (string.Join(", ", counted) != "tea, coffee, mug, filter")
        throw new Exception("CountBy keeps first-seen order");
    // Watch out: before .NET 9, GroupBy and Count give the same counts
    var older = orders.GroupBy(order => order.Product)
        .Select(group => (group.Key, group.Count()))
        .OrderBy(pair => pair.Key, StringComparer.Ordinal)
        .Select(pair => $"{pair.Key} {pair.Item2}");
    var newer = linesPerProduct.Select(pair => $"{pair.Key} {pair.Value}");
    if (!older.SequenceEqual(newer)) throw new Exception("same counts");
}

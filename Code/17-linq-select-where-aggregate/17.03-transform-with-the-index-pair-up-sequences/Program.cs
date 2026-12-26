// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.3.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // the two-argument Select passes the index second
    var numbered = orders
        .Select((order, index) =>
            $"{index + 1}. {order.Customer}: {order.Product} x{order.Quantity}")
        .ToList();
    Console.WriteLine("packing slip:");
    foreach (var line in numbered)
        Console.WriteLine($"    {line}");

    // .NET 9's Index() passes the index first and gives the same lines
    var indexed = orders.Index()
        .Select(pair => $"{pair.Index + 1}. {pair.Item.Customer}: "
            + $"{pair.Item.Product} x{pair.Item.Quantity}")
        .ToList();
    if (!indexed.SequenceEqual(numbered)) throw new Exception("Index()");
    // Range(start, count): the second number is a count
    if (!Enumerable.Range(1, 5).SequenceEqual([1, 2, 3, 4, 5]))
        throw new Exception("Range takes a count");
}

// Code 17.3.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    int[] discounts = [10, 0, 5];

    // Zip pairs the items and stops at the shorter sequence
    var discounted = orders
        .Zip(discounts, (order, discount) =>
        {
            var price = order.UnitPrice * (100 - discount) / 100;
            return $"{order.Product}: {order.UnitPrice} -> {price}";
        })
        .ToList();
    Console.WriteLine("discounted prices:");
    foreach (var (index, line) in discounted.Index())
        Console.WriteLine($"    discount {index}: {line}");

    // Zip stops at the shorter sequence
    if (discounted.Count != 3) throw new Exception("three pairs");
    // Zip without a selector gives tuples
    var pairs = orders.Select(order => order.Product).Zip(discounts).ToList();
    if (pairs[2] != ("mug", 5)) throw new Exception("tuples");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.10.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // "tea" appears twice, and ToDictionary throws on a repeated key
    var prices = orders.DistinctBy(order => order.Product)
        .ToDictionary(order => order.Product, order => order.UnitPrice);
    Console.WriteLine($"products priced: {prices.Count}");
    Console.WriteLine($"price of tea: {prices["tea"]}");

    var customers = orders.Select(order => order.Customer).ToHashSet();
    Console.WriteLine($"customers: {customers.Count}");
    var listed = customers.Contains("Mary") ? "yes" : "no";
    Console.WriteLine($"Mary is a customer: {listed}");

    // Watch out: ToDictionary throws on a repeated key
    try
    {
        orders.ToDictionary(order => order.Customer, order => order.Product);
        throw new Exception("ToDictionary should throw");
    }
    catch (ArgumentException error)
    {
        var expected =
            "An item with the same key has already been added. Key: John Smith";
        if (error.Message != expected)
            throw new Exception($"unexpected message: {error.Message}");
    }
    // Watch out: the indexer throws on a missing key
    try
    {
        var spoon = prices["spoon"];
        throw new Exception($"indexer should throw, got {spoon}");
    }
    catch (KeyNotFoundException) { }
}

// Code 17.10.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var bought = orders.ToLookup(order => order.Customer,
        order => order.Product);
    Console.WriteLine("purchases:");
    foreach (var name in new[] { "John Smith", "Mary", "Sam", "Kim" })
    {
        var products = string.Join(", ", bought[name]);
        var shown = products == "" ? "nothing" : products;
        Console.WriteLine($"    {name} bought: {shown}");
    }

    // Watch out: a lookup gives an empty sequence for a missing key
    if (bought["Kim"].Any()) throw new Exception("Kim has no products");
    if (bought.Contains("Kim")) throw new Exception("Kim is not a key");
}

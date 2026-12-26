// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.7.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // with a seed: the accumulator starts at 0
    var basketTotal = orders.Aggregate(0,
        (total, order) => total + order.Quantity * order.UnitPrice);
    Console.WriteLine($"basket total: {basketTotal}");

    // without a seed: the first item starts the accumulator
    var longest = orders.Select(order => order.Product)
        .Aggregate((kept, next) => next.Length > kept.Length ? next : kept);
    Console.WriteLine($"longest product name: {longest}");

    // without a seed, an empty sequence throws; with a seed, the seed comes back
    string[] noProducts = [];
    try
    {
        noProducts.Aggregate((kept, _) => kept);
        throw new Exception("expected InvalidOperationException");
    }
    catch (InvalidOperationException) { }
    if (noProducts.Aggregate(0, (total, name) => total + name.Length) != 0)
        throw new Exception("seed");
    // a long seed accepts int items: int widens to long
    long bigTotal = orders.Aggregate(0L,
        (total, order) => total + order.Quantity * order.UnitPrice);
    if (bigTotal != 4250) throw new Exception("4250");
    // MaxBy keeps the first of equal maximums
    if (orders.Select(order => order.Product).MaxBy(name => name.Length) != "coffee")
        throw new Exception("coffee");
}

// Code 17.7.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // a seed of another type: the product names as one line
    var productList = orders.Aggregate("", (list, order) =>
        list.Length == 0 ? order.Product : list + ", " + order.Product);
    Console.WriteLine($"products: {productList}");

    if (productList != string.Join(", ", orders.Select(order => order.Product)))
        throw new Exception("same line");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.8.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var anyFree = orders.Any(order => order.Quantity == 0);
    var allPaid = orders.All(order => order.Quantity > 0);
    Console.WriteLine($"any free line: {(anyFree ? "yes" : "no")}");
    Console.WriteLine($"all lines paid: {(allPaid ? "yes" : "no")}");

    var products = orders.Select(order => order.Product).ToList();
    var mugSold = products.Contains("mug");
    Console.WriteLine($"mug sold: {(mugSold ? "yes" : "no")}");

    // Watch out: on no items, Any is false and All is true
    List<(string Customer, string Product, int Quantity, int UnitPrice)> none = [];
    if (none.Any(order => order.Quantity == 0))
        throw new Exception("Any on no items is false");
    if (!none.All(order => order.Quantity > 0))
        throw new Exception("All on no items is true");
}

// Code 17.8.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var (customer, _, quantity, price) =
        orders.First(order => order.Product == "coffee");
    Console.WriteLine($"first coffee: {customer}, {quantity} x {price}");
    var spoon = orders.FirstOrDefault(order => order.Product == "spoon");
    Console.WriteLine($"spoon order: {spoon.Customer ?? "none"}");

    // Watch out: First throws when nothing matches
    try
    {
        orders.First(order => order.Product == "spoon");
        throw new Exception("First should throw");
    }
    catch (InvalidOperationException error)
    {
        if (error.Message != "Sequence contains no matching element")
            throw new Exception($"unexpected message: {error.Message}");
    }
    // Watch out: FirstOrDefault on a tuple gives the default tuple, not null
    if (spoon.Customer is not null || spoon.Quantity != 0)
        throw new Exception("FirstOrDefault gives (null, null, 0, 0)");
    // Watch out: First stops at the first match
    var lookedAt = 0;
    orders.First(order => { lookedAt++; return order.Product == "coffee"; });
    if (lookedAt != 2) throw new Exception("First looked at two lines");
}

// Code 17.8.5
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var untilFree = orders.TakeWhile(order => order.Quantity > 0)
        .Select(order => order.Product);
    Console.WriteLine(
        $"before the first free line: {string.Join(", ", untilFree)}");
    var fromSam = orders.SkipWhile(order => order.Customer != "Sam")
        .Select(order => order.Product);
    Console.WriteLine($"from Sam on: {string.Join(", ", fromSam)}");

    // Watch out: TakeWhile stops at the first failure; Where keeps going
    if (orders.TakeWhile(order => order.UnitPrice < 1000).Count() != 1)
        throw new Exception("TakeWhile stops at Mary's coffee");
    if (orders.Where(order => order.UnitPrice < 1000).Count() != 4)
        throw new Exception("Where keeps four lines");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.2.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // keep the orders with a quantity above zero
    var paid = orders.Where(order => order.Quantity > 0).ToList();
    Console.WriteLine($"paid lines: {paid.Count}");

    // filter, then map
    var teaBuyers = orders
        .Where(order => order.Product == "tea")
        .Select(order => order.Customer)
        .ToList();
    Console.WriteLine($"tea buyers: {string.Join(", ", teaBuyers)}");

    // Where keeps the source order
    if (paid[3].Customer != "Sam") throw new Exception("order kept");
    // a value tuple is a struct, so the list holds copies
    if (!paid[0].GetType().IsValueType) throw new Exception("value tuple");
    // Select runs only on the items that pass the Where
    var mapped = 0;
    _ = orders.Where(order => order.Product == "tea")
        .Select(order => { mapped++; return order.Customer; }).ToList();
    if (mapped != 2) throw new Exception("Select ran on two orders");
}

// Code 17.2.3
{
    int[] lineTotals = [900, 1200, 800, 1350, 0];

    // the lambda receives the number itself
    var big = lineTotals.Where(total => total >= 1000).ToList();
    Console.WriteLine($"big lines: [{string.Join(", ", big)}]");
}

// Code 17.2.5
{
    string[] quantityTexts = ["2", "x", "3", ""];

    // TryParse gives a number or null, OfType<int> drops the nulls
    var quantities = quantityTexts
        .Select(text => int.TryParse(text, out var num) ? num : (int?)null)
        .OfType<int>()
        .ToList();
    Console.WriteLine($"quantities: [{string.Join(", ", quantities)}]");

    // keep the gaps, then drop the nulls before the sum
    int?[] parsed = quantityTexts
        .Select(text => int.TryParse(text, out var num) ? num : (int?)null)
        .ToArray();
    var total = parsed.Where(quantity => quantity != null)
        .Sum(quantity => quantity!.Value);
    Console.WriteLine($"total units: {total}");

    // TryParse allows spaces around the number
    if (!(int.TryParse(" 3", out var spaced) && spaced == 3))
        throw new Exception("spaces allowed");
    // Sum over int? skips the nulls on its own
    if (parsed.Sum() != 5) throw new Exception("Sum skips nulls");
    // the empty string fails
    if (int.TryParse("", out _)) throw new Exception("empty fails");
}

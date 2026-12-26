// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.4.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // one entry per unit: a sequence per order, run together
    var units = orders
        .SelectMany(order => Enumerable.Repeat(order.Product, order.Quantity))
        .ToList();
    Console.WriteLine($"units ({units.Count}): {string.Join(", ", units)}");

    // every word of every description
    string[] descriptions = ["green tea", "dark roast coffee", "big mug"];
    var words = descriptions.SelectMany(text => text.Split(' ')).ToList();
    Console.WriteLine($"words: {string.Join(", ", words)}");

    // the filter with quantity 0 adds nothing
    if (units.Contains("filter")) throw new Exception("no filter");
    // a string is a sequence of chars in C#
    if (descriptions.SelectMany(text => text).Count() != 33)
        throw new Exception("33 chars");
}

// Code 17.4.3
{
    string[] products = ["tea", "coffee", "mug"];
    string[] sizes = ["S", "L"];

    // two from clauses: every product in every size
    var variants = (from product in products
                    from size in sizes
                    select $"{product}-{size}").ToList();
    Console.WriteLine($"variants: {string.Join(", ", variants)}");

    // every pair of customers once: a where after the two from clauses
    string[] customers = ["John Smith", "Mary", "Sam"];
    var pairs = (from first in customers
                 from second in customers
                 where string.CompareOrdinal(first, second) < 0
                 select $"{first} & {second}").ToList();
    Console.WriteLine($"pairs: {string.Join(", ", pairs)}");

    // the method syntax of the two from clauses gives the same variants
    var bySelectMany = products
        .SelectMany(product => sizes, (product, size) => $"{product}-{size}")
        .ToList();
    if (!bySelectMany.SequenceEqual(variants)) throw new Exception("SelectMany");
    // ordinal comparison puts "Z" before "a"
    if (string.CompareOrdinal("Z", "a") >= 0) throw new Exception("ordinal");
}

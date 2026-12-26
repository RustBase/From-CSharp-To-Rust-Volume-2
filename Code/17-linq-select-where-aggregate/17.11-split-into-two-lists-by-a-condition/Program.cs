// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.11.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var paid = orders.Where(order => order.Quantity > 0).ToList();
    var free = orders.Where(order => order.Quantity == 0).ToList();
    var paidProducts = paid.Select(order => order.Product);
    var freeProducts = free.Select(order => order.Product);
    Console.WriteLine($"paid lines: {string.Join(", ", paidProducts)}");
    Console.WriteLine($"free lines: {string.Join(", ", freeProducts)}");
    var revenue = paid.Sum(order => order.Quantity * order.UnitPrice);
    Console.WriteLine($"paid revenue: {revenue}");

    // Watch out: two Where calls ask the question twice per line
    var asked = 0;
    orders.Where(order => { asked++; return order.Quantity > 0; }).ToList();
    orders.Where(order => { asked++; return order.Quantity == 0; }).ToList();
    if (asked != 10) throw new Exception("two Where calls ask 10 times");
    // Watch out: a lookup on a bool gives an empty sequence for a missing side
    var byPrice = orders.ToLookup(order => order.UnitPrice < 5000);
    if (byPrice[true].Count() != 5 || byPrice[false].Any())
        throw new Exception("every line is under 5000");
}

// Code 17.11.3
{
    string[] typed = ["2", "x", "3", ""];

    var byValid = typed.ToLookup(text => int.TryParse(text, out _));
    Console.WriteLine($"valid texts: {string.Join(", ", byValid[true])}");
    Console.WriteLine($"rejected texts: {byValid[false].Count()}");
}

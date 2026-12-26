// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.5.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var priced = 0;
    var lineTotals = orders.Select(order =>
    {
        priced++;
        Console.WriteLine($"    pricing {order.Product}");
        return order.Quantity * order.UnitPrice;
    });
    Console.WriteLine("query defined");
    foreach (var (index, total) in lineTotals.Index())
    {
        Console.WriteLine($"    total {index}: {total}");
        if (total > 1000)
        {
            Console.WriteLine("    over 1000, stop");
            break;
        }
    }
    Console.WriteLine($"stopped after {priced} of {orders.Count} lines");

    // a query that is never enumerated never runs its lambda
    var touched = 0;
    var unused = orders.Select(order => { touched++; return order.Quantity; });
    if (touched != 0) throw new Exception("never ran");
}

// Code 17.5.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var priced = 0;
    var query = orders.Select(order =>
    {
        priced++;
        return order.Quantity * order.UnitPrice;
    });
    // ToList runs the query now, once
    var totals = query.ToList();
    var revenue = totals.Sum();
    var biggest = totals.Max();
    Console.WriteLine($"revenue {revenue}, biggest line {biggest}");
    Console.WriteLine($"collected {totals.Count} totals, priced {priced} lines");

    // enumerating the query itself again runs it again: 5 + 5 + 5
    _ = query.Sum() + query.Sum();
    if (priced != 15) throw new Exception("ran three times");
    // the query sees an order added after it was defined
    var paid = orders.Where(order => order.Quantity > 0);
    orders.Add(("Kim", "mug", 1, 800));
    if (paid.Count() != 5) throw new Exception("sees the new order");
    // adding during the foreach throws
    try
    {
        foreach (var order in paid) orders.Add(("Alex", "tea", 1, 450));
        throw new Exception("expected InvalidOperationException");
    }
    catch (InvalidOperationException) { }
}

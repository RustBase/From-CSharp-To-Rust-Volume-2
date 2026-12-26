// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.1.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // one line total per order, in the same order
    List<int> lineTotals =
        orders.Select(order => order.Quantity * order.UnitPrice).ToList();
    Console.WriteLine($"line totals: [{string.Join(", ", lineTotals)}]");

    // one field of each order
    List<string> products = orders.Select(order => order.Product).ToList();
    Console.WriteLine($"products: {string.Join(", ", products)}");

    // Select leaves the source list as it was
    if (orders.Count != 5 || orders[0].Customer != "John Smith")
        throw new Exception("orders unchanged");
    // one result per item, in the same order
    if (!lineTotals.SequenceEqual([900, 1200, 800, 1350, 0]))
        throw new Exception("line totals");
}

// Code 17.1.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // ToList names the target type in the method
    var customers = orders.Select(order => order.Customer).ToList();
    Console.WriteLine($"customers: {string.Join(", ", customers)}");

        var initials = string.Concat(orders.Select(order => order.Product[0]));
    Console.WriteLine($"initials: {initials}");

        var queue =
        new Queue<int>(orders.Select(order => order.Quantity * order.UnitPrice));
    if (queue.TryDequeue(out var first))
        Console.WriteLine($"queue: first out {first}, {queue.Count} left");

    // Dequeue on an empty queue throws
    try
    {
        new Queue<int>().Dequeue();
        throw new Exception("expected InvalidOperationException");
    }
    catch (InvalidOperationException) { }
    if (new Queue<int>().TryDequeue(out _))
        throw new Exception("TryDequeue on an empty queue is false");
}

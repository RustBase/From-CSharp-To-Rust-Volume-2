// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

using System.Linq.Expressions;

// Code 17.14.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var report =
        from order in orders
        let total = order.Quantity * order.UnitPrice
        where total >= 900
        orderby total descending
        select $"{order.Customer} {order.Product} {total}";
    Console.WriteLine("lines of 900 cents or more:");
    var index = 0;
    foreach (var line in report)
    {
        Console.WriteLine($"    line {index}: {line}");
        index++;
    }

    // Takeaway 1: the method chain the compiler writes gives the same lines
    var byMethods = orders
        .Select(order => new { order, total = order.Quantity * order.UnitPrice })
        .Where(pair => pair.total >= 900)
        .OrderByDescending(pair => pair.total)
        .Select(pair => $"{pair.order.Customer} {pair.order.Product} {pair.total}");
    if (!report.SequenceEqual(byMethods))
        throw new Exception("query syntax is the method chain");
}

// Code 17.14.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    var minQuantity = 1;

    var spent = orders.AsQueryable()
        .Where(order => order.Quantity >= minQuantity)
        .GroupBy(order => order.Customer)
        .Select(group => new { Customer = group.Key,
            Total = group.Sum(order => order.Quantity * order.UnitPrice) })
        .OrderBy(row => row.Customer, StringComparer.Ordinal);
    Console.WriteLine("spent per customer:");
    foreach (var row in spent)
    {
        Console.WriteLine($"    {row.Customer} spent {row.Total}");
    }

    // Takeaway 3: the IQueryable holds the whole query as an expression tree
    if (spent.Expression is not MethodCallExpression { Method.Name: "OrderBy" })
        throw new Exception("the outermost call is OrderBy");
    if (!spent.Expression.ToString().Contains(".Where("))
        throw new Exception("the tree holds the Where call");
    // Takeaway 3: a lambda typed as Expression is data, with a readable body
    Expression<Func<int, bool>> atLeastOne = quantity => quantity >= 1;
    if (atLeastOne.Body.ToString() != "(quantity >= 1)")
        throw new Exception($"body is {atLeastOne.Body}");
    if (!atLeastOne.Compile()(2)) throw new Exception("compiles back to code");
    // Watch out: after AsEnumerable, Where runs in the program
    var local = orders.AsQueryable().AsEnumerable()
        .Where(order => order.Quantity >= minQuantity);
    if (local is IQueryable) throw new Exception("AsEnumerable leaves IQueryable");
}

// Code 17.14.5
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var paidQuery = orders.Where(order => order.Quantity > 0);
    Console.WriteLine($"paid lines: {paidQuery.Count()}");
    Console.WriteLine($"paid units: {paidQuery.Sum(order => order.Quantity)}");

    // Takeaway 4: two questions run the stored query twice
    var calls = 0;
    var counted = orders.Where(order => { calls++; return order.Quantity > 0; });
    var lines = counted.Count();
    var units = counted.Sum(order => order.Quantity);
    if (calls != 10) throw new Exception($"two walks, got {calls} calls");
    // Watch out: Min on no ints throws
    List<int> noPrices = [];
    try
    {
        var lowest = noPrices.Min();
        throw new Exception($"Min should throw, got {lowest}");
    }
    catch (InvalidOperationException) { }
    // Watch out: First and the seedless Aggregate throw too
    try
    {
        var first = noPrices.First();
        throw new Exception($"First should throw, got {first}");
    }
    catch (InvalidOperationException) { }
    try
    {
        var sum = noPrices.Aggregate((left, right) => left + right);
        throw new Exception($"Aggregate should throw, got {sum}");
    }
    catch (InvalidOperationException) { }
}

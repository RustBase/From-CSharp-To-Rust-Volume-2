// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.13.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var products = orders.Select(order => order.Product).Distinct();
    Console.WriteLine($"products: {string.Join(", ", products)}");
    var firstLines = orders.DistinctBy(order => order.Customer)
        .Select(order => $"{order.Customer} {order.Product}");
    Console.WriteLine(
        $"first line per customer: {string.Join(", ", firstLines)}");
}

// Code 17.13.3
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    var teaBuyers = orders.Where(order => order.Product == "tea")
        .Select(order => order.Customer);
    var spenders = orders.Where(order => order.UnitPrice > 500)
        .Select(order => order.Customer);
    var either = teaBuyers.Union(spenders).Order(StringComparer.Ordinal);
    var both = teaBuyers.Intersect(spenders).Order(StringComparer.Ordinal);
    var teaOnly = teaBuyers.Except(spenders).Order(StringComparer.Ordinal);
    Console.WriteLine($"tea or over 500: {string.Join(", ", either)}");
    Console.WriteLine($"tea and over 500: {string.Join(", ", both)}");
    Console.WriteLine($"tea only: {string.Join(", ", teaOnly)}");

    // Watch out: Union keeps first-seen order
    var unsorted = string.Join(", ", teaBuyers.Union(spenders));
    if (unsorted != "John Smith, Sam, Mary")
        throw new Exception($"Union keeps first-seen order, got {unsorted}");
}

// Code 17.13.5
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    (string Name, string City)[] customers =
        [("John Smith", "Lisbon"), ("Mary", "Oslo"), ("Kim", "Rome")];

    var shipped = orders.Join(customers,
        order => order.Customer, customer => customer.Name,
        (order, customer) =>
            $"{order.Customer} {order.Product} ships to {customer.City}")
        .ToList();
    Console.WriteLine("shipping list:");
    for (var index = 0; index < shipped.Count; index++)
    {
        Console.WriteLine($"    line {index}: {shipped[index]}");
    }

    // Watch out: Sam's line is dropped
    if (shipped.Count != 4 || shipped.Any(line => line.StartsWith("Sam")))
        throw new Exception("Join drops Sam's line");
    // Watch out: a repeated key in the table gives two rows per line
    (string Name, string City)[] twice =
        [("John Smith", "Lisbon"), ("John Smith", "Porto")];
    var rows = orders.Join(twice, order => order.Customer,
        customer => customer.Name, (order, customer) => customer.City);
    if (rows.Count() != 4) throw new Exception("two rows for each line");
}

// Code 17.13.7
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];
    (string Name, string City)[] customers =
        [("John Smith", "Lisbon"), ("Mary", "Oslo"), ("Kim", "Rome")];

    var linesOf = customers.GroupJoin(orders,
        customer => customer.Name, order => order.Customer,
        (customer, lines) => (customer.Name, customer.City,
            Products: string.Join(", ", lines.Select(order => order.Product))));
    Console.WriteLine("orders per customer:");
    foreach (var (name, city, products) in linesOf)
    {
        var shown = products == "" ? "no orders" : products;
        Console.WriteLine($"    {name} in {city}: {shown}");
    }
}

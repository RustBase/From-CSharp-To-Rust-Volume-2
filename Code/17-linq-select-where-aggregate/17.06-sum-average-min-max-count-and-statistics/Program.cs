// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 17.6.1
{
    List<(string Customer, string Product, int Quantity, int UnitPrice)> orders =
    [
        ("John Smith", "tea", 2, 450), ("Mary", "coffee", 1, 1200),
        ("John Smith", "mug", 1, 800), ("Sam", "tea", 3, 450),
        ("Mary", "filter", 0, 300),
    ];

    // a selector inside Sum, Count, Average and Min
    var revenue = orders.Sum(order => order.Quantity * order.UnitPrice);
    var paid = orders.Count(order => order.Quantity > 0);
    Console.WriteLine($"revenue: {revenue}, paid lines: {paid}");
    var average = orders.Average(order => order.Quantity * order.UnitPrice);
    Console.WriteLine($"average line: {average}");
    var cheapest = orders.Min(order => order.Quantity * order.UnitPrice);
    Console.WriteLine($"cheapest line: {cheapest}");

    // MaxBy gives back the whole order
    var dearest = orders.MaxBy(order => order.Quantity * order.UnitPrice);
    Console.WriteLine($"dearest line: {dearest.Customer}'s {dearest.Product}");

    // Average, Min and Max throw on an empty list; Sum gives 0
    List<(string Customer, string Product, int Quantity, int UnitPrice)> empty = [];
    if (empty.Sum(order => order.Quantity) != 0) throw new Exception("sum 0");
    try
    {
        empty.Min(order => order.Quantity);
        throw new Exception("expected InvalidOperationException");
    }
    catch (InvalidOperationException) { }
    // Sum over int is checked and throws on overflow
    try
    {
        new[] { int.MaxValue, 1 }.Sum();
        throw new Exception("expected OverflowException");
    }
    catch (OverflowException) { }
    // on a tie, MaxBy and MinBy both return the first
    var teas = orders.Where(order => order.Product == "tea");
    if (teas.MaxBy(order => order.UnitPrice).Customer != "John Smith")
        throw new Exception("MaxBy keeps the first");
    if (teas.MinBy(order => order.UnitPrice).Customer != "John Smith")
        throw new Exception("MinBy keeps the first");
}

// Code 17.6.3
{
    double[] week = [11, 7, 12, 9, 11];

    if (Mean(week) is double average && Median(week) is double middle)
        Console.WriteLine($"mean: {average}, median: {middle}");
    if (Mean([]) is null)
        Console.WriteLine("empty week: no mean");

    static double? Mean(double[] values) =>
        values.Length == 0 ? null : values.Average();

    static double? Median(double[] values)
    {
        var sorted = values.Order().ToArray();
        var half = sorted.Length / 2;
        return sorted.Length switch
        {
            0 => null,
            var size when size % 2 == 0 => (sorted[half - 1] + sorted[half]) / 2,
            _ => sorted[half],
        };
    }

    // Order() sorts a copy
    if (week[0] != 11) throw new Exception("week unchanged");
    // Average throws on an empty array
    try
    {
        Array.Empty<double>().Average();
        throw new Exception("expected InvalidOperationException");
    }
    catch (InvalidOperationException) { }
}

// Code 17.6.5
{
    double[] week = [11, 7, 12, 9, 11];

    if (StandardDeviation(week) is double spread)
        Console.WriteLine($"standard deviation: {spread}");
    if (StandardDeviation([11]) is null)
        Console.WriteLine("one day: no standard deviation");

    static double? StandardDeviation(double[] values)
    {
        if (values.Length < 2) return null;
        var average = values.Average();
        var squares = values.Sum(day => Math.Pow(day - average, 2));
        return Math.Sqrt(squares / (values.Length - 1));
    }

    // the population form divides by n and is smaller
    var mean = week.Average();
    var population = Math.Sqrt(week.Sum(day => Math.Pow(day - mean, 2)) / week.Length);
    if (Math.Round(population * 1000) != 1789) throw new Exception("population");
}

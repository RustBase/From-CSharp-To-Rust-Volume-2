// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.7.1
{
    List<int> times = [3012, 2655, 3012, 2710, 2899];

    Console.WriteLine($"sorted as registered: {(IsSorted(times) ? "yes" : "no")}");
    times.Sort();
    Console.WriteLine($"times: [{string.Join(", ", times)}]");
    Console.WriteLine($"after sorting: {(IsSorted(times) ? "yes" : "no")}");

    // Watch out: the same loop over doubles calls a list with NaN sorted
    double[] paces = [4.43, double.NaN, 4.52];
    if (!IsSortedPaces(paces)) throw new Exception("the > loop finds no pair out of order");
    // Watch out: an empty list and a one-element list are sorted
    if (!IsSorted([]) || !IsSorted([2655])) throw new Exception("empty and single are sorted");
    // Watch out: BinarySearch does not check, and misses 2899 here
    List<int> raceOrder = [3012, 2655, 3012, 2710, 2899];
    if (raceOrder.BinarySearch(2899) >= 0) throw new Exception("BinarySearch misses 2899");
}

// Code 16.7.3
{
    List<(string Name, int Time, int Age)> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    // Zip pairs each runner with the next one
    var byTime = results.Zip(results.Skip(1))
        .All(pair => pair.First.Time <= pair.Second.Time);
    Console.WriteLine($"results by time: {(byTime ? "yes" : "no")}");
    results = [.. results.OrderBy(runner => runner.Time)];
    byTime = results.Zip(results.Skip(1))
        .All(pair => pair.First.Time <= pair.Second.Time);
    Console.WriteLine($"after sorting by time: {(byTime ? "yes" : "no")}");
    var strictly = results.Zip(results.Skip(1))
        .All(pair => pair.First.Time < pair.Second.Time);
    Console.WriteLine($"strictly increasing: {(strictly ? "yes" : "no")}");

    // Takeaway 3: the stable OrderBy kept John Smith before Sam
    if (results[3].Name != "John Smith" || results[4].Name != "Sam")
        throw new Exception("OrderBy is stable");
}

// the base class library has no IsSorted, so we loop over neighbors
static bool IsSorted(List<int> values)
{
    for (var i = 1; i < values.Count; i++)
    {
        if (values[i - 1] > values[i]) return false;
    }
    return true;
}

static bool IsSortedPaces(double[] values)
{
    for (var i = 1; i < values.Length; i++)
    {
        if (values[i - 1] > values[i]) return false;
    }
    return true;
}

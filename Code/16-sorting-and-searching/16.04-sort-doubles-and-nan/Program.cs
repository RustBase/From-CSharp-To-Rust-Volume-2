// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.4.1
{
    double[] paces = [4.52, 4.43, double.NaN, 5.02];
    Console.WriteLine($"paces: [{string.Join(", ", paces)}]");

    // the default order puts NaN first; this key moves it to the end
    var nanLast = paces.OrderBy(pace => double.IsNaN(pace))
        .ThenBy(pace => pace).ToArray();
    Console.WriteLine($"NaN last: [{string.Join(", ", nanLast)}]");

    // Array.Sort and Order() put NaN before every number
    var sorted = paces.ToArray();
    Array.Sort(sorted);
    if (!double.IsNaN(sorted[0]) || sorted[1] != 4.43)
        throw new Exception("Array.Sort puts NaN first");
    if (!double.IsNaN(paces.Order().First())) throw new Exception("Order");
    if (double.NaN.CompareTo(4.43) >= 0) throw new Exception("NaN below numbers");
    // Watch out: OrderByDescending puts NaN last
    var slowestFirst = paces.OrderByDescending(pace => pace).ToArray();
    if (!double.IsNaN(slowestFirst[3]) || slowestFirst[0] != 5.02)
        throw new Exception("OrderByDescending puts NaN last");
}

// Code 16.4.3
{
    double[] paces = [4.52, 4.43, double.NaN, 5.02];

    // keep the runners who finished, then sort what is left
    var finished = paces.Where(pace => !double.IsNaN(pace)).Order().ToArray();
    Console.WriteLine($"finished only: [{string.Join(", ", finished)}]");
}

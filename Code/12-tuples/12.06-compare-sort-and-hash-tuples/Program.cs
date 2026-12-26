// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.6.1
{
    var florist = (3, 1);
    var bakery = (3, 4);
    var library = (-2, 5);
    var depot = (0, 0);

    // CompareTo goes element by element: 3 ties 3, then 1 < 4
    var floristFirst = florist.CompareTo(bakery) < 0 ? "yes" : "no";
    Console.WriteLine($"florist before bakery: {floristFirst}");
    // -2 < 0 decides at once
    var libraryFirst = library.CompareTo(depot) < 0 ? "yes" : "no";
    Console.WriteLine($"library before depot: {libraryFirst}");
    var same = bakery == (3, 4) ? "yes" : "no";
    Console.WriteLine($"bakery is at (3, 4): {same}");

    // Takeaway 2: CompareTo returns a negative int
    if (florist.CompareTo(bakery) >= 0) throw new Exception("CompareTo");
    if (!bakery.Equals((3, 4))) throw new Exception("Equals compares elements");
}

// Code 12.6.3
{
    List<(int, int)> squares = [(3, 4), (-2, 5), (0, 0), (3, 1)];
    // by Item1, then by Item2
    squares.Sort();
    for (var index = 0; index < squares.Count; index++)
        Console.WriteLine($"    square {index}: {squares[index]}");

    if (squares[0].ToString() != "(-2, 5)") throw new Exception("ToString");
    // Watch out: (double, double) tuples sort in C#
    List<(double, double)> points = [(3.5, 4.0), (-2.0, 5.5)];
    points.Sort();
    if (points[0] != (-2.0, 5.5)) throw new Exception("double tuples sort");
}

// Code 12.6.5
{
    (int, int)[] deliveries = [(3, 4), (-2, 5), (3, 4), (3, 1), (3, 4), (-2, 5)];
    var counts = new Dictionary<(int, int), int>();
    foreach (var square in deliveries)
        counts[square] = counts.GetValueOrDefault(square) + 1;

    (int, int)[] squares = [(-2, 5), (0, 0), (3, 1), (3, 4)];
    foreach (var square in squares)
    {
        var count = counts.GetValueOrDefault(square);
        Console.WriteLine($"    deliveries at {square}: {count}");
    }

    if (counts.Count != 3) throw new Exception("one entry per square");
    // Watch out: (double, double) is a valid key in C#
    var byPoint = new Dictionary<(double, double), int> { [(0.5, 1.5)] = 1 };
    if (byPoint[(0.5, 1.5)] != 1) throw new Exception("double tuple key");
}

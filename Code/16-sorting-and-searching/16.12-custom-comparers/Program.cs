// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.12.1
using Runner = (string Name, int Time, int Age);

{
    List<Runner> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    var board = new List<Runner>(results);
    // the method converts to a Comparison<Runner>
    board.Sort(VeteransFirst);
    Console.WriteLine("noticeboard:");
    foreach (var (place, (name, time, age)) in board.Index())
        Console.WriteLine($"    place {place}: {name} ({age}, {time} s)");

    // Watch out: swapping the arguments reverses the order
    var reversed = new List<Runner>(results);
    reversed.Sort((left, right) => VeteransFirst(right, left));
    if (reversed[0].Name != "Sam") throw new Exception("reversed starts with Sam");
    // an IComparer<Runner> class gives the same order as the method
    if (!results.Order(new VeteransFirstComparer()).SequenceEqual(board))
        throw new Exception("the class gives the same order");
}

// Code 16.12.3
{
    List<Runner> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    // Min and Max want an IComparer<Runner>, so the method is wrapped
    var boardOrder = Comparer<Runner>.Create(VeteransFirst);
    Console.WriteLine($"top of the board: {results.Min(boardOrder).Name}");
    Console.WriteLine($"end of the board: {results.Max(boardOrder).Name}");

    // Watch out: Order takes the wrapped method too
    if (!results.Order(boardOrder).SequenceEqual(results.Order(new VeteransFirstComparer())))
        throw new Exception("Comparer.Create gives the same order");
}

// veterans (40 and over) first, then by time, then by name
static int VeteransFirst(Runner left, Runner right)
{
    var byVeteran = (right.Age >= 40).CompareTo(left.Age >= 40);
    if (byVeteran != 0) return byVeteran;
    var byTime = left.Time.CompareTo(right.Time);
    if (byTime != 0) return byTime;
    return string.CompareOrdinal(left.Name, right.Name);
}

// the same order as an IComparer<Runner> class
sealed class VeteransFirstComparer : IComparer<Runner>
{
    public int Compare(Runner left, Runner right)
    {
        var byVeteran = (right.Age >= 40).CompareTo(left.Age >= 40);
        if (byVeteran != 0) return byVeteran;
        var byTime = left.Time.CompareTo(right.Time);
        if (byTime != 0) return byTime;
        return string.CompareOrdinal(left.Name, right.Name);
    }
}

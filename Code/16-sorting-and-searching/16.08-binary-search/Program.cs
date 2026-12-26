// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.8.1
{
    List<int> times = [2655, 2710, 2899, 3012, 3012];

    var found = times.BinarySearch(2899);
    if (found >= 0) Console.WriteLine($"2899 found at index {found}");
    else Console.WriteLine($"2899 missing, would go at index {~found}");
    var missing = times.BinarySearch(2800);
    if (missing >= 0) Console.WriteLine($"2800 found at index {missing}");
    else Console.WriteLine($"2800 missing, would go at index {~missing}");
    // a negative result is the complement of the insertion point
    var insertionIndex = times.BinarySearch(2800);
    if (insertionIndex < 0) insertionIndex = ~insertionIndex;
    times.Insert(insertionIndex, 2800);
    Console.WriteLine($"after inserting 2800: [{string.Join(", ", times)}]");

    // Takeaway 1: the raw result for 2800 was -3, and ~(-3) is 2
    if (missing != -3 || ~missing != 2) throw new Exception("~2 is -3");
    // Watch out: inserting at the raw negative result throws
    try
    {
        times.Insert(times.BinarySearch(2750), 2750);
        throw new Exception("Insert(-3, ...) should throw");
    }
    catch (ArgumentOutOfRangeException) { }
    // Watch out: with duplicates, either 3012 may be found
    List<int> sortedTimes = [2655, 2710, 2899, 3012, 3012];
    var any3012 = sortedTimes.BinarySearch(3012);
    if (any3012 != 3 && any3012 != 4) throw new Exception("3012 at 3 or 4");
    // Watch out: unsorted input reports 2899 as missing
    List<int> raceOrder = [3012, 2655, 3012, 2710, 2899];
    if (raceOrder.BinarySearch(2899) >= 0) throw new Exception("misses 2899");
    // Watch out: a value past the end gives ~Count, which is -7
    if (times.BinarySearch(4000) != ~6 || ~6 != -7) throw new Exception("~Count");
}

// Code 16.8.3
{
    List<(string Name, int Time, int Age)> results =
        [("Mary", 2655, 41), ("Kim", 2710, 52), ("Alex", 2899, 38),
         ("John Smith", 3012, 34), ("Sam", 3012, 29)];

    // BinarySearch compares whole items: a stand-in item and a comparer
    var byTime = Comparer<(string Name, int Time, int Age)>.Create(
        (left, right) => left.Time.CompareTo(right.Time));
    var index = results.BinarySearch(("", 2710, 0), byTime);
    if (index >= 0) Console.WriteLine($"2710 was run by {results[index].Name}");
    else Console.WriteLine("nobody ran 2710");
    index = results.BinarySearch(("", 2750, 0), byTime);
    if (index >= 0) Console.WriteLine($"2750 was run by {results[index].Name}");
    else Console.WriteLine("nobody ran 2750");

    // Takeaway 3: the missing time has a place too, ~2
    if (index != ~2) throw new Exception("2750 would go at index 2");
}

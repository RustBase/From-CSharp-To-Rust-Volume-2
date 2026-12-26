// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.12.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // every second day: Monday, Wednesday, Friday, Sunday
    var everyOther = steps.Where((_, index) => index % 2 == 0).ToList();
    Console.WriteLine($"every other day: [{string.Join(", ", everyOther)}]");
    // every second day from Tuesday
    var fromTuesday = steps.Where((_, index) => index % 2 == 1).ToList();
    Console.WriteLine($"from Tuesday: [{string.Join(", ", fromTuesday)}]");

    // Watch out: a step of zero throws when the query runs
    try
    {
        _ = steps.Where((_, index) => index % 0 == 0).ToList();
        throw new Exception("i % 0 should throw");
    }
    catch (DivideByZeroException) { }
}

// Code 11.12.3
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // walk backward; the list does not change
    var newestFirst = Enumerable.Reverse(steps).ToList();
    Console.WriteLine($"newest first: [{string.Join(", ", newestFirst)}]");
    Console.WriteLine($"still in order: [{string.Join(", ", steps)}]");
    // turn the list itself around
    steps.Reverse();
    Console.WriteLine($"after reverse: [{string.Join(", ", steps)}]");

    // Reverse(index, count) turns part of the list around
    List<int> weekendSwapped = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    weekendSwapped.Reverse(5, 2);
    if (weekendSwapped[5] != 9800 || weekendSwapped[6] != 7700)
        throw new Exception("weekend swapped");
}

// Code 11.12.5
{
    List<int> synced = [4200, 4200, 8100, 6500, 6500, 6500, 12000];

    // Distinct builds a new sequence; synced is unchanged
    var cleaned = synced.Distinct().ToList();
    Console.WriteLine($"cleaned: [{string.Join(", ", cleaned)}]");
    Console.WriteLine($"removed: {synced.Count - cleaned.Count}");

    // Watch out: Distinct removes repeats wherever they are
    List<int> scattered = [4200, 8100, 4200];
    if (!scattered.Distinct().SequenceEqual([4200, 8100]))
        throw new Exception("Distinct removes non-adjacent repeats");
}

// Code 11.12.7
{
    List<List<int>> weeks = [[4200, 8100], [6500, 12000, 3900]];

    // SelectMany walks each inner list in turn; ToList builds one list
    var days = weeks.SelectMany(week => week).ToList();
    Console.WriteLine($"days: [{string.Join(", ", days)}]");
    Console.WriteLine($"count: {days.Count}");

    if (weeks.Count != 2) throw new Exception("weeks unchanged");
}

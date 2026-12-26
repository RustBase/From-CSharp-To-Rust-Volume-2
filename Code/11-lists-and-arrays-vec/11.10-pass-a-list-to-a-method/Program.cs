// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.10.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700];
    Console.WriteLine($"Mon to Sat: {WeeklyTotal(steps)} steps");
    AddDay(steps, 9800);
    Console.WriteLine($"with Sunday: {WeeklyTotal(steps)} steps");
    Console.WriteLine($"days: {steps.Count}");

    // reads only
    static int WeeklyTotal(IReadOnlyList<int> week)
    {
        var total = 0;
        foreach (var day in week)
            total += day;
        return total;
    }

    // changes the caller's list
    static void AddDay(List<int> week, int day) => week.Add(day);

    // An IReadOnlyList<int> parameter also takes an array
    if (WeeklyTotal([4200, 8100]) != 12300) throw new Exception("array");
    if (steps.Count != 7) throw new Exception("the caller's list grew");
}

// Code 11.10.3
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    List<int> season = [];
    Archive(steps, season);
    Console.WriteLine($"season: {season.Count} days");

    static void Archive(List<int> week, List<int> season) =>
        season.AddRange(week);

    // Watch out: the caller still holds the week and may change it
    steps.Add(5000);
    if (steps.Count != 8 || season.Count != 7)
        throw new Exception("the caller's list lives on");
}

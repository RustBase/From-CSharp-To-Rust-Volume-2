// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.1.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    Console.WriteLine($"steps: [{string.Join(", ", steps)}]");
    List<string> members = ["John Smith", "Mary", "Sam"];
    Console.WriteLine($"members: {string.Join(", ", members)}");

    var log = new List<int>();
    log.Add(4200);
    log.Add(8100);
    Console.WriteLine($"log: {log.Count} days");

    var week = new List<int>(7);
    Console.WriteLine($"week before: {week.Count} days");
    foreach (var day in steps)
    {
        week.Add(day);
    }
    Console.WriteLine($"week after: {week.Count} days");

    // Watch out: C#'s Capacity is exactly what was asked for
    if (new List<int>(7).Capacity != 7) throw new Exception("capacity");
}

// Code 11.1.3
{
    var counters = Enumerable.Repeat(0, 7).ToList();
    counters[2] = 6500;
    Console.WriteLine($"counters: [{string.Join(", ", counters)}]");

    List<string> members = ["John Smith", "Mary", "Sam"];
    var notes = Enumerable.Repeat("", members.Count).ToList();
    notes[1] += "new record";
    for (var index = 0; index < notes.Count; index++)
    {
        Console.WriteLine($"    note {index}: '{notes[index]}'");
    }

    // Watch out: Enumerable.Repeat with an object repeats one reference
    var builders = Enumerable.Repeat(new System.Text.StringBuilder(), 3)
        .ToList();
    builders[0].Append("new record");
    if (builders[2].ToString() != "new record") throw new Exception("shared");
}

// Code 11.1.5
{
    int[] week = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    Console.WriteLine($"week: {week.Length} days, {Total(week)} steps");
    var nextWeek = new int[7];
    nextWeek[0] = 5100;
    nextWeek[1] = 6300;
    Console.WriteLine($"next week: {Total(nextWeek)} steps");
    List<int> log = [5100, 6300, 7000];
    Console.WriteLine($"log: {Total(log)} steps");

    // Watch out: assigning an array gives a second name for the same array
    var copy = week;
    copy[0] = 0;
    if (week[0] != 0) throw new Exception("arrays are shared");

    static int Total(IReadOnlyList<int> days)
    {
        var total = 0;
        foreach (var day in days)
        {
            total += day;
        }
        return total;
    }
}

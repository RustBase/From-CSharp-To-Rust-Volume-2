// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.11.1
{
    List<(string Name, int Time, int Age)> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    var fastest = results.OrderBy(runner => runner.Time).Take(3).ToList();
    Console.WriteLine("three fastest:");
    foreach (var (place, runner) in fastest.Index())
        Console.WriteLine($"    place {place}: {runner.Name} ({runner.Time} s)");
    var oldest = results.OrderByDescending(runner => runner.Age).Take(3).ToList();
    Console.WriteLine("three oldest:");
    foreach (var (place, runner) in oldest.Index())
        Console.WriteLine($"    place {place}: {runner.Name} ({runner.Age})");

    // Watch out: a tie at the cut; the stable OrderBy keeps John Smith
    if (results.OrderBy(runner => runner.Time).Take(4).Last().Name != "John Smith")
        throw new Exception("OrderBy keeps John Smith at the cut");
    // Watch out: Take past the end keeps all five
    if (results.OrderBy(runner => runner.Time).Take(10).Count() != 5)
        throw new Exception("Take(10) of five gives five");
}

// Code 16.11.3
{
    List<(string Name, int Time, int Age)> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    // the podium cut-off is the third fastest time
    var third = results.OrderBy(runner => runner.Time).ElementAt(2);
    Console.WriteLine($"podium cut-off: {third.Name} ({third.Time} s)");
}

// Code 16.11.5
{
    List<(string Name, int Time, int Age)> results =
        [("John Smith", 3012, 34), ("Mary", 2655, 41), ("Sam", 3012, 29),
         ("Kim", 2710, 52), ("Alex", 2899, 38)];

    // the comparer makes Dequeue hand back the slowest kept time
    var slowestFirst = Comparer<int>.Create((left, right) => right.CompareTo(left));
    var podium = new PriorityQueue<string, int>(slowestFirst);
    foreach (var runner in results)
    {
        podium.Enqueue(runner.Name, runner.Time);
        if (podium.Count > 3) podium.Dequeue();
    }
    Console.WriteLine("podium, slowest first:");
    byte turn = 0;
    while (podium.TryDequeue(out var name, out var time))
    {
        Console.WriteLine($"    turn {turn}: {name} ({time} s)");
        turn++;
    }
}

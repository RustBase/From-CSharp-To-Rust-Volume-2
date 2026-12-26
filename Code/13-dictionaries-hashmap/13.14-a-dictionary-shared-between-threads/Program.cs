// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

using System.Collections.Concurrent;

// Code 13.14.1
{
    string[] tillOne = ["apples", "pears", "apples", "plums"];
    string[] tillTwo = ["plums", "apples", "apples", "pears"];
    var sales = new ConcurrentDictionary<string, int>();
    var threads = new List<Thread>();
    foreach (var till in new[] { tillOne, tillTwo })
    {
        var thread = new Thread(() =>
        {
            foreach (var item in till)
                sales.AddOrUpdate(item, 1, (_, count) => count + 1);
        });
        thread.Start();
        threads.Add(thread);
    }
    // join first, print after, so the output is the same every run
    foreach (var thread in threads)
        thread.Join();
    foreach (var item in new[] { "apples", "pears", "plums" })
        Console.WriteLine($"    {item}: {sales[item]}");

    // Watch out: many updates from many threads lose none
    var busy = new ConcurrentDictionary<string, int>();
    Parallel.For(0, 8, _ =>
    {
        for (var round = 0; round < 1000; round++)
            busy.AddOrUpdate("apples", 1, (_, count) => count + 1);
    });
    if (busy["apples"] != 8000) throw new Exception("expected 8000");
}

// Code 13.14.3
{
    string[] tillOne = ["apples", "pears", "apples", "plums"];
    string[] tillTwo = ["plums", "apples", "apples", "pears"];
    var totals = new Dictionary<string, int>();
    var gate = new Lock();
    // Parallel.Invoke waits for both actions before it returns
    Parallel.Invoke(() => Record(tillOne), () => Record(tillTwo));
    foreach (var item in new[] { "apples", "pears", "plums" })
        Console.WriteLine($"    {item}: {totals[item]}");

    void Record(string[] till)
    {
        foreach (var item in till)
        {
            lock (gate)
                totals[item] = totals.GetValueOrDefault(item) + 1;
        }
    }
}

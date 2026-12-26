// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.6.1
{
    List<(int Day, int Amount)> transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    using var enumerator = transactions.GetEnumerator();
    // the look-ahead, kept by hand
    var hasItem = enumerator.MoveNext();
    while (hasItem)
    {
        var (day, net) = enumerator.Current;
        var count = 1;
        // step on, and keep the item when it is on the same day
        while ((hasItem = enumerator.MoveNext())
            && enumerator.Current.Day == day)
        {
            net += enumerator.Current.Amount;
            count++;
        }
        var noun = count == 1 ? "transaction" : "transactions";
        Console.WriteLine($"    day {day}: {count} {noun}, net {net}");
    }
}

// Code 18.6.3
{
    List<(int Day, int Amount)> transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    int? openDay = null;
    int net = 0, count = 0;
    foreach (var (day, amount) in transactions)
    {
        // a new day: write the open one first
        if (openDay is int open && open != day)
        {
            Console.WriteLine(DayLine(open, count, net));
            (net, count) = (0, 0);
        }
        (openDay, net, count) = (day, net + amount, count + 1);
    }
    // the last day is still open after the loop
    if (openDay is int last)
    {
        Console.WriteLine(DayLine(last, count, net));
    }

    static string DayLine(int day, int count, int net) =>
        $"    day {day}: {count} {(count == 1 ? "transaction" : "transactions")}"
        + $", net {net}";
}

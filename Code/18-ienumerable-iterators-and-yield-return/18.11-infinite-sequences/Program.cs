// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.11.1
{
    string[] months = ["Jan", "Feb", "Mar"];

    // Zip stops at the shorter side
    foreach (var (number, month) in CountFrom(1001).Zip(months))
    {
        Console.WriteLine($"    statement {number}: {month}");
    }

    // Watch out: a byte counter wraps round to 0 without a word
    var bytes = ByteCountFrom(250).Take(7).ToList();
    if (bytes[5] != 255 || bytes[6] != 0) throw new Exception("byte wraps");

    static IEnumerable<int> CountFrom(int start)
    {
        for (var number = start; ; number++)
        {
            yield return number;
        }
    }

    static IEnumerable<byte> ByteCountFrom(byte start)
    {
        for (var number = start; ; number++)
        {
            yield return number;
        }
    }
}

// Code 18.11.3
{
    // the count is part of the call
    var standingOrder = Enumerable.Repeat(-25, 4).ToList();
    Console.WriteLine($"standing order: [{string.Join(", ", standingOrder)}]");
    Console.WriteLine($"total: {standingOrder.Sum()}");

    var payDays = Cycle([1, 15]).Take(5);
    Console.WriteLine($"payment days: [{string.Join(", ", payDays)}]");

    // Watch out: the guard in Cycle makes an empty list end at once
    if (Cycle(Array.Empty<int>()).Any()) throw new Exception("empty cycle");
    // Takeaway 2: every Repeat overload takes a value and a count
    var repeats = typeof(Enumerable).GetMethods()
        .Where(method => method.Name == "Repeat").ToList();
    if (repeats.Count == 0 || repeats.Any(method => method.GetParameters().Length != 2))
        throw new Exception("Repeat needs its count");

    static IEnumerable<T> Cycle<T>(IReadOnlyList<T> items)
    {
        // without this line an empty list would loop forever
        if (items.Count == 0) yield break;
        while (true)
        {
            foreach (var item in items)
            {
                yield return item;
            }
        }
    }
}

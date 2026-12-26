// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.2.1
{
    List<(int Day, int Amount)> transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    using var enumerator = transactions.GetEnumerator();
    if (enumerator.MoveNext())
    {
        Console.WriteLine(
            $"first: day {enumerator.Current.Day}, {enumerator.Current.Amount}");
    }
    if (enumerator.MoveNext())
    {
        Console.WriteLine(
            $"second: day {enumerator.Current.Day}, {enumerator.Current.Amount}");
    }
    var position = 2;
    while (enumerator.MoveNext())
    {
        var (day, amount) = enumerator.Current;
        Console.WriteLine($"    transaction {position}: day {day}, {amount}");
        position++;
    }

    // Watch out: Current before MoveNext is default on a List<T>
    using var fresh = transactions.GetEnumerator();
    if (fresh.Current != (0, 0)) throw new Exception("default before MoveNext");
    // after the end, MoveNext keeps answering false, and Current is default
    if (enumerator.MoveNext() || enumerator.MoveNext()) throw new Exception("false at the end");
    if (enumerator.Current != (0, 0)) throw new Exception("default after the end");

    // Watch out: an array's enumerator throws instead of returning default
    (int Day, int Amount)[] array = [.. transactions];
    IEnumerable<(int Day, int Amount)> sequence = array;
    using var arrayEnumerator = sequence.GetEnumerator();
    try
    {
        _ = arrayEnumerator.Current;
        throw new Exception("Current before MoveNext should throw");
    }
    catch (InvalidOperationException)
    {
    }

    // Watch out: Reset on a yield return iterator throws
    using var fromYield = Statement(transactions).GetEnumerator();
    try
    {
        fromYield.Reset();
        throw new Exception("Reset should throw");
    }
    catch (NotSupportedException)
    {
    }
}

// Code 18.2.3
{
    List<(int Day, int Amount)> transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    using var rest = transactions.GetEnumerator();
    if (rest.MoveNext())
    {
        var (day, amount) = rest.Current;
        Console.WriteLine($"opening line: day {day}, {amount}");
    }
    var later = 0;
    // foreach cannot take an enumerator, so the loop calls MoveNext itself
    while (rest.MoveNext())
    {
        later += rest.Current.Amount;
    }
    Console.WriteLine($"rest of the month: {later}");
}

static IEnumerable<(int Day, int Amount)> Statement(
    List<(int Day, int Amount)> items)
{
    foreach (var transaction in items)
    {
        yield return transaction;
    }
}

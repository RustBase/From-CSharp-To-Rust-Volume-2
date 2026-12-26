// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.7.1
{
    var opening = 500;
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    List<int> balances = RunningBalances(transactions, opening).ToList();
    Console.WriteLine($"balances: [{string.Join(", ", balances)}]");
    Console.WriteLine($"lowest balance: {balances.Min()}");
    Console.WriteLine($"closing balance: {balances[^1]}");

    // a yield return method keeps the running total between items
    static IEnumerable<int> RunningBalances(
        IEnumerable<(int Day, int Amount)> items, int opening)
    {
        var balance = opening;
        foreach (var (_, amount) in items)
        {
            balance += amount;
            yield return balance;
        }
    }

    // Watch out: Select with a captured variable goes on from 670
    var running = opening;
    var withSelect = transactions.Select(transaction => running += transaction.Amount);
    if (!withSelect.SequenceEqual(balances)) throw new Exception("first pass");
    if (withSelect.First() != 790) throw new Exception("second pass from 670");
    // the yield return method starts again from the opening balance
    if (!RunningBalances(transactions, opening).SequenceEqual(balances))
        throw new Exception("iterator restarts");
    // Aggregate gives only the closing balance
    if (transactions.Aggregate(opening, (balance, transaction) => balance + transaction.Amount) != 670)
        throw new Exception("Aggregate is 670");
}

// Code 18.7.3
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    Console.WriteLine("newest first:");
    foreach (var (index, (day, amount)) in transactions.Index().Reverse())
    {
        Console.WriteLine($"    transaction {index}: day {day}, {amount}");
    }
    var lastThree = Enumerable.Reverse(transactions)
        .Take(3)
        .Select(transaction => transaction.Amount);
    Console.WriteLine($"last three: [{string.Join(", ", lastThree)}]");

    // Watch out: Reverse before Index counts from the back instead
    if (Enumerable.Reverse(transactions).Index().First().Index != 0)
        throw new Exception("index after Reverse");
    // Watch out: on an array, Reverse() is LINQ's and leaves the array alone
    int[] amounts = [120, -45, -30];
    amounts.Reverse();
    if (amounts[0] != 120) throw new Exception("array unchanged");
    // List<T>.Reverse() reverses in place
    List<int> inPlace = [120, -45, -30];
    inPlace.Reverse();
    if (inPlace[0] != -30) throw new Exception("List<T>.Reverse in place");
}

// Code 18.7.5
{
    var opening = 500;
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // Reverse reads the whole iterator into a buffer first
    var newestFirst = RunningBalances(transactions, opening).Reverse();
    Console.WriteLine(
        $"balances, newest first: [{string.Join(", ", newestFirst)}]");

    static IEnumerable<int> RunningBalances(
        IEnumerable<(int Day, int Amount)> items, int opening)
    {
        var balance = opening;
        foreach (var (_, amount) in items)
        {
            balance += amount;
            yield return balance;
        }
    }
}

// Watch out: Reverse runs the iterator to the end before its first item
{
    var reads = 0;
    IEnumerable<int> Counted()
    {
        foreach (var amount in new[] { 120, -45, -30, 200, -15, -60 })
        {
            reads++;
            yield return amount;
        }
    }
    if (Counted().Reverse().First() != -60 || reads != 6)
        throw new Exception("Reverse buffers every item");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.13.1
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    Console.WriteLine($"payments: {Describe(Payments(transactions))}");

    static IEnumerable<(int Day, int Amount)> Payments(
        (int Day, int Amount)[] transactions) =>
        transactions.Where(item => item.Amount < 0);

    static string Describe(IEnumerable<(int Day, int Amount)> items) =>
        string.Join(", ", items.Select(item => $"day {item.Day} {item.Amount}"));
}

// Code 18.13.3
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    Console.WriteLine($"deposits: {Describe(Pick(transactions, "deposits"))}");
    Console.WriteLine($"all: {Pick(transactions, "all").Count()} transactions");

    // Watch out: the caller can cast the result back to the array and change it
    if (Pick(transactions, "all") is not (int Day, int Amount)[] array)
        throw new Exception("the array shows through");
    array[0] = (1, 0);
    if (transactions[0].Amount != 0) throw new Exception("the same array");

    static IEnumerable<(int Day, int Amount)> Pick(
        (int Day, int Amount)[] transactions, string kind) => kind switch
    {
        "payments" => transactions.Where(item => item.Amount < 0),
        "deposits" => transactions.Where(item => item.Amount > 0),
        // the array itself
        _ => transactions,
    };

    static string Describe(IEnumerable<(int Day, int Amount)> items) =>
        string.Join(", ", items.Select(item => $"day {item.Day} {item.Amount}"));
}

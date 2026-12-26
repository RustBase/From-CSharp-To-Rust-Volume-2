// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.1.1
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    var checks = 0;

    // a query: it describes the work and holds no payments yet
    IEnumerable<int> payments = transactions
        .Where(transaction =>
        {
            checks++;
            return transaction.Amount < 0;
        })
        .Select(transaction => transaction.Amount);
    Console.WriteLine("payments defined");

    List<int> firstTwo = payments.Take(2).ToList();
    Console.WriteLine($"first two payments: [{string.Join(", ", firstTwo)}]");
    Console.WriteLine($"transactions checked: {checks}");

    // Take(2) stopped the Where at the third transaction
    if (checks != 3) throw new Exception("three checks");
    // Watch out: enumerating the query again runs it again from the top
    var count = payments.Count();
    if (count != 4 || checks != 9) throw new Exception("the query runs again");
}

// Code 18.1.3
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    var checks = 0;

    // ToList runs the query to the end, once
    List<int> paymentList = transactions
        .Where(transaction =>
        {
            checks++;
            return transaction.Amount < 0;
        })
        .Select(transaction => transaction.Amount)
        .ToList();
    Console.WriteLine($"all payments: [{string.Join(", ", paymentList)}]");
    Console.WriteLine($"transactions checked: {checks}");

    // a List answers from memory
    var total = paymentList.Sum();
    Console.WriteLine($"{paymentList.Count} payments, total {total}");
    Console.WriteLine($"transactions checked: {checks}");

    // reading the list twice runs no lambda
    if (paymentList.Sum() != total || checks != 6) throw new Exception("6 checks");
    // a List<int> is an IEnumerable<int> too
    IEnumerable<int> asSequence = paymentList;
    if (asSequence.Count() != 4) throw new Exception("List is IEnumerable");
}

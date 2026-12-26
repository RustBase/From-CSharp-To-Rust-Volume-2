// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.9.1
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    var payments = transactions
        .Where(item => item.Amount < 0)
        .Select(item => item.Amount);
    // each consumer runs the query from the start
    var count = payments.Count();
    var total = payments.Sum();
    Console.WriteLine($"payments: {count}");
    Console.WriteLine($"total paid: {total}");

    // Takeaway 1: Count and Sum ran the Where lambda 12 times
    var calls = 0;
    var counted = transactions
        .Where(item => { calls++; return item.Amount < 0; })
        .Select(item => item.Amount);
    if (counted.Count() != 4 || counted.Sum() != -150)
        throw new Exception("same answers");
    if (calls != 12) throw new Exception($"two runs, got {calls} calls");
    // Takeaway 2: ToList runs the query once
    calls = 0;
    var list = counted.ToList();
    if (list.Count != 4 || list.Sum() != -150 || calls != 6)
        throw new Exception("one run for the list");
    // Watch out: a yield return method runs its body again per enumeration
    var yields = 0;
    var fromMethod = Payments(transactions);
    if (fromMethod.Count() != 4 || fromMethod.Sum() != -150)
        throw new Exception("method gives the same answers");
    if (yields != 8) throw new Exception($"body ran twice, got {yields}");

    IEnumerable<int> Payments((int Day, int Amount)[] items)
    {
        foreach (var (_, amount) in items)
        {
            if (amount < 0)
            {
                yields++;
                yield return amount;
            }
        }
    }
}

// Code 18.9.3
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // carry the count and the total through one pass
    var (count, total) = transactions
        .Where(item => item.Amount < 0)
        .Aggregate((Count: 0, Total: 0),
            (sums, item) => (sums.Count + 1, sums.Total + item.Amount));
    Console.WriteLine($"payments: {count}");
    Console.WriteLine($"total paid: {total}");

    // Takeaway 3: Aggregate ran the Where lambda once per transaction
    var calls = 0;
    var folded = transactions
        .Where(item => { calls++; return item.Amount < 0; })
        .Aggregate((Count: 0, Total: 0),
            (sums, item) => (sums.Count + 1, sums.Total + item.Amount));
    if (folded != (4, -150) || calls != 6) throw new Exception("one pass");
}

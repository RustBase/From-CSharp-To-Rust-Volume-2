// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.8.1
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // one Select per half
    var days = transactions.Select(item => item.Day).ToList();
    var amounts = transactions.Select(item => item.Amount).ToList();
    Console.WriteLine($"days: [{string.Join(", ", days)}]");
    Console.WriteLine($"amounts: [{string.Join(", ", amounts)}]");

    // Takeaway 1: two Selects over a query read the source twice
    var reads = 0;
    var source = transactions.Select(item => { reads++; return item; });
    var countedDays = source.Select(item => item.Day).ToList();
    var countedAmounts = source.Select(item => item.Amount).ToList();
    if (reads != 12) throw new Exception($"two passes, got {reads} reads");
    if (!countedDays.SequenceEqual(days) || !countedAmounts.SequenceEqual(amounts))
        throw new Exception("same lists");
    // Takeaway 2: Zip puts the pairs back together
    if (!days.Zip(amounts).SequenceEqual(transactions))
        throw new Exception("Zip restores the pairs");
    // Takeaway 1: LINQ has no Unzip
    if (typeof(Enumerable).GetMethods().Any(method => method.Name == "Unzip"))
        throw new Exception("no Unzip in LINQ");
}

// Code 18.8.3
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // a sorted set and a list, filled in one loop
    var paymentDays = new SortedSet<int>();
    var payments = new List<int>();
    foreach (var (day, amount) in transactions)
    {
        if (amount < 0)
        {
            paymentDays.Add(day);
            payments.Add(amount);
        }
    }
    Console.WriteLine($"payment days: {{{string.Join(", ", paymentDays)}}}");
    Console.WriteLine($"payments: [{string.Join(", ", payments)}]");

    // Takeaway 3: the set dropped the repeated day
    if (paymentDays.Count != 4 || payments.Count != 4)
        throw new Exception("four days, four payments");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.5.1
{
    (int Day, int Amount)[] lastMonth = [(30, -25), (31, 80)];
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // Concat runs one sequence after the other
    List<int> twoMonths = lastMonth
        .Concat(transactions)
        .Select(transaction => transaction.Amount)
        .ToList();
    Console.WriteLine($"two months: [{string.Join(", ", twoMonths)}]");
    Console.WriteLine($"net over two months: {twoMonths.Sum()}");
}

// Code 18.5.3
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    var pageSize = 3;
    for (var page = 1; page <= 3; page++)
    {
        // skip the pages before this one, then take one page
        List<(int Day, int Amount)> items =
            transactions.Skip((page - 1) * pageSize).Take(pageSize).ToList();
        Console.WriteLine($"    page {page}: [{string.Join(", ", items)}]");
    }

    // the page after the last one is empty
    if (transactions.Skip(6).Take(3).Any()) throw new Exception("empty");
    // Take(10) on six items gives six
    if (transactions.Take(10).Count() != 6) throw new Exception("six");
    // Watch out: a range past the end throws
    try
    {
        _ = transactions[6..9];
        throw new Exception("range past the end should throw");
    }
    catch (ArgumentOutOfRangeException)
    {
    }
}

// Code 18.5.5
{
    List<List<(int Day, int Amount)>> weeks =
    [
        [(1, 120), (1, -45), (2, -30)],
        [(4, 200), (4, -15), (5, -60)],
    ];

    // SelectMany with nothing to transform runs the weeks together
    var month = weeks.SelectMany(week => week).ToList();
    var net = month.Sum(transaction => transaction.Amount);
    Console.WriteLine($"from the weeks: {month.Count} transactions, net {net}");

    // Watch out: OfType<int>() drops the nulls from a list of int?
    int?[] parsed = [120, null, -45];
    if (!parsed.OfType<int>().SequenceEqual([120, -45]))
        throw new Exception("OfType drops nulls");
}

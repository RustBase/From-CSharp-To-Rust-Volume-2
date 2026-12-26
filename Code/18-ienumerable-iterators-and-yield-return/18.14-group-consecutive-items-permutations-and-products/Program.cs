// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.14.1
{
    (int Day, int Amount)[] transactions =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    // a new group starts each time the day changes
    var days = new List<(int Day, int Total)>();
    foreach (var (day, amount) in transactions)
    {
        if (days.Count > 0 && days[^1].Day == day)
            days[^1] = (day, days[^1].Total + amount);
        else
            days.Add((day, amount));
    }
    foreach (var (day, total) in days)
    {
        Console.WriteLine($"    day {day}: {total}");
    }

    // Watch out: GroupBy groups the whole sequence
    (int Day, int Amount)[] withCorrection = [(1, 120), (1, -45), (2, -30), (1, 10)];
    var keys = withCorrection.GroupBy(item => item.Day).Select(group => group.Key);
    if (!keys.SequenceEqual([1, 2])) throw new Exception("GroupBy is not consecutive");
    // Watch out: Chunk cuts by size
    if (transactions.Chunk(4).Count() != 2) throw new Exception("Chunk cuts by size");
}

// Code 18.14.3
{
    int[] payments = [-45, -30, -15, -60];

    // every pair j < k, each pair once
    var index = 0;
    foreach (var (first, second) in Pairs(payments))
    {
        if (first + second == -75)
            Console.WriteLine($"    pair {index}: {first}, {second}");
        index++;
    }

    // Takeaway 3: six pairs
    if (Pairs(payments).Count() != 6) throw new Exception("6 pairs");
    // Watch out: told apart by position
    int[] repeated = [-15, -15, -60];
    if (Pairs(repeated).Count() != 3 || Pairs(repeated).Distinct().Count() != 2)
        throw new Exception("by position");

    static IEnumerable<(T, T)> Pairs<T>(IReadOnlyList<T> items)
    {
        for (var j = 0; j < items.Count; j++)
        {
            for (var k = j + 1; k < items.Count; k++)
            {
                yield return (items[j], items[k]);
            }
        }
    }
}

// Code 18.14.5
{
    string[] standingOrders = ["rent", "phone", "gym"];
    var index = 0;
    foreach (var order in Permutations(standingOrders))
    {
        Console.WriteLine($"    order {index}: {string.Join(", ", order)}");
        index++;
    }

    // Watch out: the counts grow fast
    (int Day, int Amount)[] six =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];
    if (Permutations(six).Count() != 720) throw new Exception("720 orders");

    static IEnumerable<List<T>> Permutations<T>(IReadOnlyList<T> items)
    {
        if (items.Count == 0)
        {
            yield return [];
            yield break;
        }
        for (var j = 0; j < items.Count; j++)
        {
            var rest = items.Where((_, position) => position != j).ToList();
            foreach (var tail in Permutations(rest))
            {
                yield return [items[j], .. tail];
            }
        }
    }
}

// Code 18.14.7
{
    int[] days = [1, 15];
    string[] accounts = ["current", "savings"];

    // for each day, every account
    var product = from day in days
                  from account in accounts
                  select (day, account);
    foreach (var (day, account) in product)
    {
        Console.WriteLine($"    day {day}: {account}");
    }

    // Takeaway 5: SelectMany is the same product
    var bySelectMany = days.SelectMany(day => accounts.Select(account => (day, account)));
    if (!bySelectMany.SequenceEqual(product)) throw new Exception("same product");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.3.1
using System.Runtime.InteropServices;

var opening = 500;
List<(int Day, int Amount)> transactions =
    [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

// a span over the list's storage hands out each tuple by ref
foreach (ref var transaction in CollectionsMarshal.AsSpan(transactions))
{
    if (transaction.Amount < 0)
    {
        transaction.Amount -= 1;
    }
}
Console.WriteLine($"with fees: [{string.Join(", ", transactions)}]");
var total = transactions.Sum(transaction => transaction.Amount);
Console.WriteLine($"closing balance: {opening + total}");

List<(int Day, int Amount)> original =
    [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

// the index loop writes a whole new tuple back
List<(int Day, int Amount)> byIndex = [.. original];
for (var i = 0; i < byIndex.Count; i++)
{
    if (byIndex[i].Amount < 0)
    {
        byIndex[i] = (byIndex[i].Day, byIndex[i].Amount - 1);
    }
}
if (!byIndex.SequenceEqual(transactions)) throw new Exception("index loop");

// Watch out: Add inside foreach over the list throws at run time
List<(int Day, int Amount)> withFeeLines = [.. original];
try
{
    foreach (var transaction in withFeeLines)
    {
        if (transaction.Amount < 0)
        {
            withFeeLines.Add((transaction.Day, -1));
        }
    }
    throw new Exception("Add inside foreach should throw");
}
catch (InvalidOperationException)
{
}

// Watch out: List<T>.ForEach hands the lambda a copy of each tuple
List<(int Day, int Amount)> withForEach = [.. original];
withForEach.ForEach(transaction => transaction.Amount -= 1);
if (!withForEach.SequenceEqual(original)) throw new Exception("copies only");

// Watch out: Add during the span loop does not throw, and later writes
// through the span miss the list once it has moved to new storage
List<(int Day, int Amount)> spanAndAdd = [.. original];
var capacity = spanAndAdd.Capacity;
foreach (ref var transaction in CollectionsMarshal.AsSpan(spanAndAdd))
{
    if (transaction.Amount < 0)
    {
        transaction.Amount -= 1;
        spanAndAdd.Add((transaction.Day, -1));
    }
}
if (capacity != 6 || spanAndAdd.Count != 10) throw new Exception("4 lines added");
// the first fee reached the list, the three after the move did not
if (spanAndAdd[1].Amount != -46 || spanAndAdd[2].Amount != -30)
    throw new Exception("writes after the move are lost");

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.12.1
(int Day, int Amount)[] transactions =
    [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

// a query: an iterator object and a delegate call per item
var chainTotal = transactions
    .Where(item => item.Amount < 0)
    .Sum(item => item.Amount);
Console.WriteLine($"chain total: {chainTotal}");

// the loop that hot C# code is written as
var loopTotal = 0;
foreach (var (_, amount) in transactions)
{
    if (amount < 0) loopTotal += amount;
}
Console.WriteLine($"loop total: {loopTotal}");

// Takeaway 1: the same answer
if (chainTotal != loopTotal) throw new Exception("same total");
// Takeaway 3: the query allocates on the heap, the loop allocates nothing
SumWithQuery();
SumWithLoop();
var before = GC.GetAllocatedBytesForCurrentThread();
SumWithQuery();
var afterQuery = GC.GetAllocatedBytesForCurrentThread();
SumWithLoop();
var afterLoop = GC.GetAllocatedBytesForCurrentThread();
if (afterQuery - before <= 0) throw new Exception("the query allocates");
if (afterLoop - afterQuery != 0) throw new Exception("the loop does not allocate");
// Takeaway 3: Where returns an object of a class, behind the interface
var query = transactions.Where(item => item.Amount < 0);
if (!query.GetType().IsClass) throw new Exception("an iterator object");
// Takeaway 3: the lambda is a delegate
Func<(int Day, int Amount), bool> isPayment = item => item.Amount < 0;
if (isPayment is not Delegate) throw new Exception("a delegate");
// Takeaway 4: Aggregate carries a running balance
var closing = transactions.Aggregate(500, (balance, item) => balance + item.Amount);
if (closing != 670) throw new Exception("closing balance");

int SumWithQuery() =>
    transactions.Where(item => item.Amount < 0).Sum(item => item.Amount);

int SumWithLoop()
{
    var total = 0;
    foreach (var (_, amount) in transactions)
    {
        if (amount < 0) total += amount;
    }
    return total;
}

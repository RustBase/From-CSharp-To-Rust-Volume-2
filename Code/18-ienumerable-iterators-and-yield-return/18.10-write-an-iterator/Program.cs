// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.10.1
{
    string[] lines = ["01 +120", "01 -45", "END", "02 -30"];
    var index = 0;
    foreach (var (day, amount) in ReadStatement(lines))
    {
        Console.WriteLine($"    transaction {index}: day {day}, {amount}");
        index++;
    }

    // Takeaway 2: nothing after END is read, and the total is 75
    if (ReadStatement(lines).Sum(item => item.Amount) != 75)
        throw new Exception("total before END");
    if (ReadStatement(["01 +120", "02 -30"]).Count() != 2)
        throw new Exception("stops when the lines run out");
    // Watch out: the check inside an iterator method waits for MoveNext
    var statement = ReadStatementChecked([]);
    var thrown = false;
    try
    {
        foreach (var _ in statement) { }
    }
    catch (ArgumentException)
    {
        thrown = true;
    }
    if (!thrown) throw new Exception("the check runs on the first MoveNext");
    // Watch out: MoveNext takes no argument, so nothing can be sent in
    if (typeof(System.Collections.IEnumerator).GetMethod("MoveNext")!
        .GetParameters().Length != 0)
        throw new Exception("MoveNext takes no argument");

    static IEnumerable<(int Day, int Amount)> ReadStatement(string[] lines)
    {
        foreach (var line in lines)
        {
            // the END marker is the yield break
            if (line == "END") yield break;
            var parts = line.Split(' ');
            yield return (int.Parse(parts[0]), int.Parse(parts[1]));
        }
    }

    static IEnumerable<(int Day, int Amount)> ReadStatementChecked(string[] lines)
    {
        if (lines.Length == 0) throw new ArgumentException("empty statement");
        foreach (var transaction in ReadStatement(lines))
        {
            yield return transaction;
        }
    }
}

// Code 18.10.3
{
    var nextNumber = 1001;
    var numbers = StatementNumbers().Take(3).ToList();
    Console.WriteLine($"statement numbers: [{string.Join(", ", numbers)}]");
    Console.WriteLine($"next free number: {nextNumber}");

    // the local function captures nextNumber, shared with the code around it
    IEnumerable<int> StatementNumbers()
    {
        while (true)
        {
            yield return nextNumber++;
        }
    }
}

// Code 18.10.5
{
    var goals = SavingsGoals(50).ToList();
    Console.WriteLine($"savings goals: [{string.Join(", ", goals)}]");

    // Watch out: the iterator method doubles only when asked
    var calls = 0;
    var firstThree = Doubling(50).Take(3).ToList();
    if (calls != 2) throw new Exception($"two doublings, got {calls}");

    static IEnumerable<int> SavingsGoals(int start)
    {
        // each goal is worked out from the one before
        for (var goal = start; ; goal *= 2)
        {
            yield return goal;
            if (goal > 1000) yield break;
        }
    }

    IEnumerable<int> Doubling(int start)
    {
        for (var goal = start; ; goal = Twice(goal))
        {
            yield return goal;
        }
    }

    int Twice(int goal)
    {
        calls++;
        return goal * 2;
    }
}

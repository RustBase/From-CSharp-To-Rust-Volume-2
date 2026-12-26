// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.2.1
List<int> steps = [8100, 6500, 12000, 3900, 7700];

steps.Add(9800);
Console.WriteLine($"Sunday added: [{string.Join(", ", steps)}]");
steps.Insert(0, 4200);
Console.WriteLine($"Monday inserted: [{string.Join(", ", steps)}]");
int[] nextWeek = [5300, 7100];
steps.AddRange(nextWeek);
Console.WriteLine($"next week appended: [{string.Join(", ", steps)}]");
Console.WriteLine($"days: {steps.Count}");

// Takeaway 4: Insert at Count appends, like Add
List<int> shortList = [5000];
shortList.Insert(shortList.Count, 6000);
if (shortList.Count != 2 || shortList[1] != 6000) throw new Exception("append");

// Watch out: in C# steps[0] copies the number out
var first = steps[0];
steps.Add(6200);
if (first != 4200) throw new Exception("first");

// Watch out: Insert past the end throws ArgumentOutOfRangeException
try
{
    List<int> one = [5000];
    one.Insert(5, 6000);
    throw new Exception("Insert should have thrown");
}
catch (ArgumentOutOfRangeException)
{
}

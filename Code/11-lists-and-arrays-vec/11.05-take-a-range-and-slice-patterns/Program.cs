// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.5.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    var weekdays = steps.GetRange(0, 5);
    var weekend = steps[5..];
    Console.WriteLine($"weekdays: [{string.Join(", ", weekdays)}]");
    Console.WriteLine($"weekend: [{string.Join(", ", weekend)}]");

    var midweek = steps.GetRange(2, 3);
    midweek[0] = 0;
    Console.WriteLine($"midweek copy: [{string.Join(", ", midweek)}]");
    Console.WriteLine($"Wednesday is still: {steps[2]}");

    // Watch out: a range past the end throws
    try
    {
        _ = steps.GetRange(5, 4);
        throw new Exception("GetRange should have thrown");
    }
    catch (ArgumentException)
    {
    }
}

// Code 11.5.3
{
    List<int> john = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    List<int> mary = [5000];
    List<int> sam = [];

    Console.WriteLine($"John Smith: {Describe(john)}");
    Console.WriteLine($"Mary: {Describe(mary)}");
    Console.WriteLine($"Sam: {Describe(sam)}");
    if (john is [var first, .., var last])
    {
        Console.WriteLine($"John Smith went from {first} to {last}");
    }

    // Watch out: on a list, .. var rest is a copy
    if (john is [_, _, .. var rest])
    {
        rest[0] = 0;
        if (john[2] != 6500) throw new Exception("rest is a copy");
    }

    static string Describe(List<int> days) => days switch
    {
        [] => "nothing logged yet",
        [var only] => $"one day, {only} steps",
        [var monday, var tuesday, .. var rest] =>
            $"Mon {monday}, Tue {tuesday}, then {rest.Count} more days",
    };
}

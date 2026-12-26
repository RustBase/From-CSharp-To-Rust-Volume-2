// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.3.1
{
    var sheet = "John Smith, Mary, John Smith, Sam, Mary, Kim";
    var names = sheet.Split(", ").Distinct().ToList();

    Console.WriteLine($"sheet: {sheet}");
    for (var index = 0; index < names.Count; index++)
        Console.WriteLine($"    {index + 1}. {names[index]}");

    // a seen-set and Add give the same list by hand
    var seen = new HashSet<string>();
    var arrivals = new List<string>();
    foreach (var name in sheet.Split(", "))
    {
        if (seen.Add(name))
            arrivals.Add(name);
    }
    if (!arrivals.SequenceEqual(names)) throw new Exception("same as Distinct");
    // Watch out: ToHashSet happens to list the names in the order of the form
    if (string.Join(", ", sheet.Split(", ").ToHashSet())
        != "John Smith, Mary, Sam, Kim")
        throw new Exception("ToHashSet order");
    // Watch out: "mary" and "Mary" are two values unless a comparer says not
    var messy = "Mary, mary, Sam";
    if (messy.Split(", ").Distinct().Count() != 3)
        throw new Exception("ordinal Distinct keeps both");
    var folded = messy.Split(", ")
        .Distinct(StringComparer.OrdinalIgnoreCase).ToList();
    if (string.Join(", ", folded) != "Mary, Sam")
        throw new Exception("ignore-case Distinct keeps the first");
}

// Code 14.3.3
{
    List<string> names =
        ["John Smith", "Mary", "John Smith", "Sam", "Mary", "Kim"];
    var before = names.Count;
    var seen = new HashSet<string>();
    names.RemoveAll(name => !seen.Add(name));

    Console.WriteLine($"repeats removed: {before - names.Count}");
    Console.WriteLine($"kept: {string.Join(", ", names)}");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.14.1
{
    var line = "Mary 4200 8100 6500";
    var roster = "John Smith,Mary,Sam";

    // on whitespace
    var words = line.Split();
    Console.WriteLine($"words: {string.Join(" | ", words)}");
    // on a separator
    var names = roster.Split(',');
    Console.WriteLine($"names: {string.Join(" | ", names)}");
    // at most two parts: the name, then the rest
    var parts = line.Split(' ', 2);
    Console.WriteLine($"name, then counts: {string.Join(" | ", parts)}");

    // Watch out: Split() keeps empty entries between repeated spaces
    var typo = "Mary  4200";
    if (!typo.Split().SequenceEqual(["Mary", "", "4200"]))
        throw new Exception("Split() keeps empties");
    var dropped = typo.Split((char[]?)null,
        StringSplitOptions.RemoveEmptyEntries);
    if (!dropped.SequenceEqual(["Mary", "4200"]))
        throw new Exception("RemoveEmptyEntries drops them");
    // Watch out: a trailing separator gives a trailing empty entry
    if (!"John Smith,Mary,".Split(',').SequenceEqual(["John Smith", "Mary", ""]))
        throw new Exception("trailing empty");
}

// Code 11.14.3
{
    var log = "Mary 4200 8100\r\nSam 3900 7700\r\n";

    // ReadLine handles \r\n and \n
    using var reader = new StringReader(log);
    byte index = 0;
    while (reader.ReadLine() is { } entry)
    {
        Console.WriteLine($"    line {index}: {entry}");
        index++;
    }

    // Watch out: Split('\n') keeps the \r and gives an empty last entry
    var rough = log.Split('\n');
    if (rough.Length != 3 || !rough[0].EndsWith('\r') || rough[2] != "")
        throw new Exception("Split on newline");
}

// Code 11.14.5
{
    string[] members = ["John Smith", "Mary", "Sam"];
    List<int> steps = [4200, 8100, 6500];

    Console.WriteLine($"members: {string.Join(", ", members)}");
    // string.Join calls ToString on each number
    Console.WriteLine($"steps: {string.Join(" + ", steps)}");

    // string.Concat joins with no separator
    if (string.Concat("Mary", "Sam") != "MarySam") throw new Exception("Concat");
    // a char separator is accepted too
    if (string.Join(',', members) != "John Smith,Mary,Sam")
        throw new Exception("char separator");
}

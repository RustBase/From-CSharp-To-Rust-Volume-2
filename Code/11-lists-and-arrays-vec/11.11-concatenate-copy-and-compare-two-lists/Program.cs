// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.11.1
{
    List<int> week = [4200, 8100, 6500, 12000, 3900];
    List<int> weekend = [7700, 9800];

    // AddRange copies the weekend's days onto the end
    week.AddRange(weekend);
    Console.WriteLine($"week: [{string.Join(", ", week)}]");
    Console.WriteLine($"weekend still has {weekend.Count} days");

    // A collection expression with spreads builds the same list
    List<int> spread = [4200, 8100, 6500, 12000, 3900, .. weekend];
    if (!spread.SequenceEqual(week)) throw new Exception("spread");
}

// Code 11.11.3
{
    List<string> members = ["John Smith", "Mary", "Sam"];

    var relay = new List<string>(members);
    // Sam sits this one out, and Mary is captain
    relay.RemoveAt(2);
    relay[1] += " (captain)";
    Console.WriteLine($"members: {string.Join(", ", members)}");
    Console.WriteLine($"relay: {string.Join(", ", relay)}");

    // a second name for the same list
    var roster = members;
    Console.WriteLine($"roster: {roster.Count} names");

    // Watch out: both names see one list
    roster.Add("Mary");
    if (members.Count != 4) throw new Exception("one list, two names");
}

// Code 11.11.5
{
    List<int> phone = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    List<int> watch = [4200, 8100, 6500, 12000, 3900, 7700, 9800];
    List<int> sam = [4200, 8100, 7000, 12000, 3900, 7700, 9800];

    var agree = phone.SequenceEqual(watch);
    Console.WriteLine($"phone and watch agree: {(agree ? "yes" : "no")}");
    var same = phone.SequenceEqual(sam);
    Console.WriteLine($"Mary and Sam agree: {(same ? "yes" : "no")}");
    // element by element, until the first difference
    var order = phone.ToArray().AsSpan().SequenceCompareTo(sam.ToArray());
    Console.WriteLine($"Mary comes before Sam: {(order < 0 ? "yes" : "no")}");

    // Watch out: == and Equals on two lists compare references
    if (phone == watch) throw new Exception("== compares references");
    if (phone.Equals(watch)) throw new Exception("Equals compares references");
}

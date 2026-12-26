// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.9.1
using System.Collections.ObjectModel;

{
    var pickList = new ObservableCollection<string>();
    // one subscriber, told about every change
    pickList.CollectionChanged += (_, change) => Console.WriteLine(
        $"added {change.NewItems![0]} at {change.NewStartingIndex}");
    pickList.Add("gloves");
    pickList.Add("tape");
    Console.WriteLine($"pick list: {string.Join(", ", pickList)}");

    // Watch out: with two handlers, a change inside one throws
    var busy = new ObservableCollection<string>();
    busy.CollectionChanged += (_, _) =>
    {
        if (busy.Count < 3) busy.Add("extra");
    };
    busy.CollectionChanged += (_, _) => { };
    var threw = false;
    try { busy.Add("gloves"); }
    catch (InvalidOperationException) { threw = true; }
    if (!threw) throw new Exception("a change inside a handler throws");
}

// Code 15.9.3
{
    var pickList = new ObservableCollection<string>(
        ["gloves", "tape", "box cutter"]);
    pickList.CollectionChanged += (_, change) => Console.WriteLine(
        $"removed {change.OldItems![0]} at {change.OldStartingIndex}");
    var changes = 0;
    pickList.CollectionChanged += (_, _) =>
    {
        changes++;
        Console.WriteLine($"changes seen by the counter: {changes}");
    };
    // both subscribers run, in the order they were added
    pickList.RemoveAt(0);
    pickList.RemoveAt(0);
    Console.WriteLine($"pick list: {string.Join(", ", pickList)}");

    // Takeaway 4: the lambda changed the captured local itself
    if (changes != 2) throw new Exception("the local counted 2");
}

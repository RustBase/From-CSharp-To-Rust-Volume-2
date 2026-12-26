// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.4.1
{
    List<string> descriptions =
        ["refund", "groceries", "bus pass", "transfer in", "coffee", "phone bill"];
    int[] amounts = [120, -45, -30, 200, -15, -60];

    // the new list shares the string objects with descriptions
    List<string> payments = descriptions
        .Zip(amounts)
        .Where(pair => pair.Second < 0)
        .Select(pair => pair.First)
        .ToList();
    Console.WriteLine($"payments: {string.Join(", ", payments)}");

    // no text was copied, and the original list is still there
    if (!ReferenceEquals(payments[0], descriptions[1]))
        throw new Exception("same string object");
    if (descriptions.Count != 6) throw new Exception("descriptions usable");
}

// Code 18.4.3
{
    List<string> payments = ["groceries", "bus pass", "coffee", "phone bill"];

    // ToUpperInvariant builds a new string for each label
    var labels = new List<string>();
    foreach (var description in payments)
    {
        labels.Add(description.ToUpperInvariant());
    }
    Console.WriteLine($"labels: {string.Join(", ", labels)}");

    // a new string object, and payments is still usable
    if (ReferenceEquals(labels[0], payments[0])) throw new Exception("new");
    if (payments.Count != 4) throw new Exception("payments usable");
}

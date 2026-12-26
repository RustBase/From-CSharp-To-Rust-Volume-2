// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.7.1
using System.Collections;

{
    int[,] grid = { { 5, 0, 2, 7 }, { 1, 3, 0, 4 }, { 6, 2, 8, 0 } };
    // one bit per bay, numbered aisle * 4 + bay
    var morning = new BitArray(12);
    for (var aisle = 0; aisle < 3; aisle++)
    {
        for (var bay = 0; bay < 4; bay++)
        {
            if (grid[aisle, bay] > 0) morning.Set(aisle * 4 + bay, true);
        }
    }
    var text = "";
    var occupied = 0;
    for (var j = 0; j < morning.Length; j++)
    {
        text += morning[j] ? '1' : '0';
        if (morning[j]) occupied++;
    }
    Console.WriteLine($"morning: {text}");
    Console.WriteLine($"occupied in the morning: {occupied}");

    // Watch out: Get past the end throws
    var threw = false;
    try { morning.Get(12); }
    catch (ArgumentOutOfRangeException) { threw = true; }
    if (!threw) throw new Exception("Get(12) throws");
    threw = false;
    try { morning.Set(12, true); }
    catch (ArgumentOutOfRangeException) { threw = true; }
    if (!threw) throw new Exception("Set(12, true) throws");
}

// Code 15.7.3
{
    var morning = new BitArray(12);
    foreach (var bay in new[] { 0, 2, 3, 4, 5, 7, 8, 9, 10 }) morning[bay] = true;
    var evening = new BitArray(12);
    foreach (var bay in new[] { 1, 3, 9 }) evening[bay] = true;
    // And and Or change the array they are called on, so copy first
    var both = new BitArray(morning).And(evening);
    var either = new BitArray(morning).Or(evening);
    var occupied = new List<int>();
    var empty = new List<int>();
    for (var bay = 0; bay < 12; bay++)
    {
        if (both[bay]) occupied.Add(bay);
        if (!either[bay]) empty.Add(bay);
    }
    Console.WriteLine($"occupied in both shifts: {string.Join(", ", occupied)}");
    Console.WriteLine($"empty all day: {string.Join(", ", empty)}");

    // Watch out: Or needs two arrays of the same length
    var threw = false;
    try { new BitArray(morning).Or(new BitArray(16)); }
    catch (ArgumentException) { threw = true; }
    if (!threw) throw new Exception("Or with a different length throws");
    // Takeaway 3: And changes the array it is called on, and returns it
    var changed = new BitArray(morning);
    var result = changed.And(evening);
    if (!ReferenceEquals(result, changed)) throw new Exception("same array");
    if (changed[0] || !changed[3]) throw new Exception("And changed it");
}

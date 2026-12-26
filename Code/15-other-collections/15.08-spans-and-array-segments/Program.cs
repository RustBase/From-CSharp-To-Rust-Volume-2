// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.8.1
{
    int[] counts = [5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];
    // aisle B is counts 4 to 7: a view, no copy
    ReadOnlySpan<int> aisleB = counts.AsSpan(4, 4);
    Console.WriteLine($"aisle B: [{string.Join(", ", aisleB.ToArray())}]");
    Console.WriteLine($"aisle B total: {Total(aisleB)}");
    var aisleC = new ArraySegment<int>(counts, 8, 4);
    Console.WriteLine($"aisle C total: {Total(aisleC)}");
    Console.WriteLine($"grid total: {Total(counts)}");

    // Watch out: a range past the end throws
    var threw = false;
    try { counts.AsSpan(10, 4); }
    catch (ArgumentOutOfRangeException) { threw = true; }
    if (!threw) throw new Exception("AsSpan(10, 4) throws");
    // Watch out: an ArraySegment can be stored in a field
    var shelf = new Shelf(aisleC);
    if (Total(shelf.Bays) != 16) throw new Exception("stored segment");
    // Watch out: a write to the array shows through a span over it
    var view = counts.AsSpan(4, 4);
    counts[5] = 9;
    if (view[1] != 9) throw new Exception("the span sees the change");
}

// Code 15.8.3
{
    int[] counts = [5, 0, 2, 7, 1, 3, 0, 4, 6, 2, 8, 0];
    // writes through the span land in the array
    Restock(counts.AsSpan(4, 4), 5);
    Console.WriteLine($"grid: [{string.Join(", ", counts)}]");
}

// Code 15.8.5
{
    int[] counts = [5, 0, 2, 7, 1, 3, 5, 4, 6, 2, 8, 0];
    // two halves of aisle B that do not overlap
    var aisleB = counts.AsSpan(4, 4);
    var front = aisleB[..2];
    var back = aisleB[2..];
    // move two units from the back half to the front half
    back[0] -= 2;
    front[0] += 2;
    Console.WriteLine($"front half: [{string.Join(", ", front.ToArray())}]");
    Console.WriteLine($"back half: [{string.Join(", ", back.ToArray())}]");
    Console.WriteLine($"grid: [{string.Join(", ", counts)}]");

    // Watch out: two spans may overlap and see each other's writes
    var first = counts.AsSpan(4, 3);
    var overlap = counts.AsSpan(5, 3);
    first[1] = 9;
    if (overlap[0] != 9) throw new Exception("overlapping spans share memory");
}

static int Total(ReadOnlySpan<int> bays)
{
    var sum = 0;
    foreach (var count in bays) sum += count;
    return sum;
}

static void Restock(Span<int> bays, int amount)
{
    for (var i = 0; i < bays.Length; i++)
    {
        if (bays[i] == 0) bays[i] = amount;
    }
}

record Shelf(ArraySegment<int> Bays);

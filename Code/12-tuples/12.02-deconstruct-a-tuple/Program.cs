// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.2.1
{
    var bakery = ("Bakery", 3, 4);
    var (name, east, north) = bakery;
    Console.WriteLine($"{name} is at ({east}, {north})");

    var leg = (("Depot", 0, 0), ("Bakery", 3, 4));
    var ((from, _, _), (to, toEast, toNorth)) = leg;
    Console.WriteLine($"leg: {from} -> {to}, ending at ({toEast}, {toNorth})");

    List<(string, int, int)> stops =
        [("Depot", 0, 0), ("Bakery", 3, 4), ("Library", -2, 5)];
    foreach (var (index, (stopName, _, stopNorth)) in stops.Index())
    {
        Console.WriteLine(
            $"    stop {index}: {stopName}, {stopNorth} blocks north");
    }

    // Watch out: foreach hands out copies, so stopNorth is a plain int
    var farNorth = 0;
    foreach (var (_, (_, _, stopNorth)) in stops.Index())
    {
        if (stopNorth > 4)
        {
            farNorth++;
        }
    }
    if (farNorth != 1) throw new Exception("one stop is more than 4 north");
    // Watch out: deconstruction goes by position, not by name
    var (_, swappedNorth, swappedEast) = bakery;
    if (swappedNorth != 3 || swappedEast != 4)
        throw new Exception("deconstruction goes by position");
}

// Code 12.2.3
{
    var nextLeg = (("Bakery", 3, 4), ("Library", -2, 5));
    var start = nextLeg.Item1.Item1;
    var end = nextLeg.Item2.Item1;
    Console.WriteLine($"{start} -> {end}: {LegBlocks(nextLeg)} blocks");

    // a leg is two stops, each a name and two coordinates
    static int LegBlocks(((string, int, int), (string, int, int)) leg)
    {
        var ((_, fromEast, fromNorth), (_, toEast, toNorth)) = leg;
        return Math.Abs(toEast - fromEast) + Math.Abs(toNorth - fromNorth);
    }
}

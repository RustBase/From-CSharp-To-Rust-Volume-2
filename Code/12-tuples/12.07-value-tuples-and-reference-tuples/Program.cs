// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.7.1
{
    // ValueTuple<string, int, int> is a struct: assignment copies it
    var bakery = ("Bakery", 3, 4);
    var nextDoor = bakery;
    nextDoor.Item2 += 1;
    Console.WriteLine($"bakery: ({bakery.Item1}, {bakery.Item2}, {bakery.Item3})");
    Console.WriteLine(
        $"next door: ({nextDoor.Item1}, {nextDoor.Item2}, {nextDoor.Item3})");

    if (bakery != ("Bakery", 3, 4)) throw new Exception("the copy is independent");
    if (!(bakery == ("Bakery", 3, 4))) throw new Exception("ValueTuple ==");
}

// Code 12.7.3
{
    // Tuple<string, int, int> is a class: assignment shares one object
    var library = Tuple.Create("Library", -2, 5);
    var routeEnd = library;
    Console.WriteLine(
        $"route ends at: ({routeEnd.Item1}, {routeEnd.Item2}, {routeEnd.Item3})");
    // a third name for the same object
    var stop = routeEnd;
    Console.WriteLine($"shared stop: {stop.Item1}");
    var same = ReferenceEquals(stop, routeEnd);
    Console.WriteLine($"same tuple: {(same ? "yes" : "no")}");

    // Watch out: == on a Tuple compares references, Equals the elements
    var otherLibrary = Tuple.Create("Library", -2, 5);
    if (library == otherLibrary) throw new Exception("Tuple == compares references");
    if (!library.Equals(otherLibrary)) throw new Exception("Tuple.Equals");
    if (!ReferenceEquals(library, routeEnd)) throw new Exception("shared");
}

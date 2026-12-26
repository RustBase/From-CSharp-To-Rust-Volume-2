// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.3.1
using System.Runtime.CompilerServices;

{
    var bakery = ("Bakery", 3, 4);

    ITuple elements = bakery;
    for (var index = 0; index < elements.Length; index++)
    {
        Console.WriteLine($"    element {index}: {elements[index]}");
    }
    var blocks = BlocksFromDepot(bakery);
    Console.WriteLine($"{bakery.Item1} is {blocks} blocks from the depot");

    static int BlocksFromDepot(ITuple stop)
    {
        var blocks = 0;
        for (var index = 0; index < stop.Length; index++)
        {
            // skip the name: only the int elements are coordinates
            if (stop[index] is int coordinate)
            {
                blocks += Math.Abs(coordinate);
            }
        }
        return blocks;
    }

    // Takeaway 1: the indexer hands back object, the ints boxed
    if (elements[1] is not int) throw new Exception("element 1 is a boxed int");
    if (elements[0] is not string) throw new Exception("element 0 is a string");
    if (elements.Length != 3) throw new Exception("Length is 3");
    // Watch out: an object[] takes the name and the numbers together
    object[] all = [bakery.Item1, bakery.Item2, bakery.Item3];
    if (all[1] is not int) throw new Exception("all[1] is a boxed int");
}

// Code 12.3.3
{
    (string Name, int[] Coordinates) library = ("Library", [-2, 5]);

    var blocks = 0;
    foreach (var coordinate in library.Coordinates)
    {
        blocks += Math.Abs(coordinate);
    }
    Console.WriteLine($"{library.Name} is {blocks} blocks from the depot");
}

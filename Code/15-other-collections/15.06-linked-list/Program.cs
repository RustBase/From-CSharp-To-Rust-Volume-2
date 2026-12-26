// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.6.1
{
    var route = new LinkedList<string>(["A4", "B2"]);
    route.AddFirst("A1");
    route.AddLast("C3");
    Console.WriteLine($"route: {string.Join(" -> ", route)}");
    Console.WriteLine($"first stop: {route.First!.Value}");
    var picked = route.First.Value;
    route.RemoveFirst();
    Console.WriteLine($"after picking {picked}: {string.Join(" -> ", route)}");
    Console.WriteLine($"stops left: {route.Count}");

    // Takeaway 2: First is null on an empty list, RemoveFirst throws
    var empty = new LinkedList<string>();
    if (empty.First is not null) throw new Exception("First is null");
    var threw = false;
    try { empty.RemoveFirst(); }
    catch (InvalidOperationException) { threw = true; }
    if (!threw) throw new Exception("RemoveFirst on empty throws");
}

// Code 15.6.3
{
    var route = new LinkedList<string>(["A1", "A4", "B2", "C3"]);
    // Find walks to the node, AddAfter links B1 in beside it
    var node = route.Find("A4");
    if (node is not null) route.AddAfter(node, "B1");
    var index = 0;
    foreach (var stop in route)
    {
        Console.WriteLine($"    stop {index}: {stop}");
        index++;
    }

    // Takeaway 3: a stop that is not on the route gives a null node
    if (route.Find("Z9") is not null) throw new Exception("Find gives null");
    // Watch out: no indexer, ElementAt walks
    if (route.ElementAt(2) != "B1") throw new Exception("third stop is B1");
}

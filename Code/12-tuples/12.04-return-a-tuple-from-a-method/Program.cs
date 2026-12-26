// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.4.1
{
    List<(string, int, int)> stops =
        [("Depot", 0, 0), ("Bakery", 3, 4), ("Library", -2, 5)];

    var (name, blocks) = NearestStop(stops, (1, 3));
    Console.WriteLine($"nearest to (1, 3): {name}, {blocks} blocks");
    var best = NearestStop(stops, (0, 5));
    Console.WriteLine($"nearest to (0, 5): {best.Name}, {best.Blocks} blocks");

    static (string Name, int Blocks) NearestStop(
        List<(string, int, int)> stops, (int East, int North) from)
    {
        (string Name, int Blocks) nearest = ("", int.MaxValue);
        foreach (var (name, east, north) in stops)
        {
            var blocks = Math.Abs(east - from.East) + Math.Abs(north - from.North);
            if (blocks < nearest.Blocks)
            {
                nearest = (name, blocks);
            }
        }
        return nearest;
    }

    // Watch out: on an empty route the starting values come back
    if (NearestStop([], (1, 3)) != ("", int.MaxValue))
        throw new Exception("empty route gives the starting values");
}

// Code 12.4.3
{
    List<(string, int, int)> stops =
        [("Depot", 0, 0), ("Bakery", 3, 4), ("Library", -2, 5)];

    if (NearestStopOrNone(stops, (1, 3)) is (var name, var blocks))
        Console.WriteLine($"nearest on the route: {name}, {blocks} blocks");
    if (NearestStopOrNone([], (1, 3)) is null)
        Console.WriteLine("nearest on an empty route: none");

    static (string Name, int Blocks)? NearestStopOrNone(
        List<(string, int, int)> stops, (int East, int North) from)
    {
        if (stops.Count == 0)
            return null;
        (string Name, int Blocks) nearest = ("", int.MaxValue);
        foreach (var (name, east, north) in stops)
        {
            var blocks = Math.Abs(east - from.East) + Math.Abs(north - from.North);
            if (blocks < nearest.Blocks)
            {
                nearest = (name, blocks);
            }
        }
        return nearest;
    }

    if (NearestStopOrNone(stops, (1, 3)) != ("Bakery", 3))
        throw new Exception("nearest to (1, 3) is the Bakery");
}

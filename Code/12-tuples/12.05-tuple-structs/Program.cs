// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.5.1
{
    var depot = (0, 0);
    var bakery = (3, 4);
    var library = (-2, 5);

    var firstLeg = BlocksBetween(depot, bakery);
    var secondLeg = BlocksBetween(bakery, library);
    Console.WriteLine($"first leg: {firstLeg.Value} blocks");
    Console.WriteLine($"second leg: {secondLeg.Value} blocks");
    var total = new Blocks(firstLeg.Value + secondLeg.Value);
    Console.WriteLine($"route: {total.Value} blocks");
    Console.WriteLine($"fee for 3 parcels: {DeliveryFee(total, 3)} cents");

    // Watch out: ToString names the property
    if (total.ToString() != "Blocks { Value = 13 }")
        throw new Exception("record struct ToString");
}

// Code 12.5.3
{
    var firstLeg = new Blocks(7);
    var secondLeg = new Blocks(6);
    var total = new Blocks(13);

    // a record struct has == but no <, so < compares the values
    var shorter = secondLeg.Value < firstLeg.Value;
    Console.WriteLine($"second leg is shorter: {(shorter ? "yes" : "no")}");
    var seven = firstLeg == new Blocks(7);
    Console.WriteLine($"first leg is 7 blocks: {(seven ? "yes" : "no")}");

    // a positional pattern takes the int back out
    if (total is Blocks(var route))
        Console.WriteLine($"route unpacked: {route} blocks");

    if (!(firstLeg != secondLeg)) throw new Exception("record struct !=");
}

static Blocks BlocksBetween(
    (int East, int North) from, (int East, int North) to) =>
    new(Math.Abs(from.East - to.East) + Math.Abs(from.North - to.North));

static int DeliveryFee(Blocks distance, int parcels) =>
    distance.Value * 100 + parcels * 50;

record struct Blocks(int Value);

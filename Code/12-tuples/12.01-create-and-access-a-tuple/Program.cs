// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.1.1
var bakery = ("Bakery", 3, 4);
Console.WriteLine($"stop: {bakery.Item1} at ({bakery.Item2}, {bakery.Item3})");

(string Name, int East, int North) library = ("Library", -2, 5);
Console.WriteLine($"stop: {library.Name} at ({library.East}, {library.North})");

var blocks = bakery.Item2 + bakery.Item3;
Console.WriteLine($"{bakery.Item1} is {blocks} blocks from the depot");

// Watch out: ToString prints the elements without quotes
if (bakery.ToString() != "(Bakery, 3, 4)")
    throw new Exception("ToString is (Bakery, 3, 4)");
// Watch out: the names are an alias, Item1 still works beside Name
if (library.Item1 != library.Name) throw new Exception("Item1 is Name");
// Watch out: a named and an unnamed tuple compare equal
if (library != ("Library", -2, 5))
    throw new Exception("named and unnamed tuples compare equal");
// Watch out: a one-element tuple is ValueTuple.Create
var depotX = ValueTuple.Create(0);
if (depotX.Item1 != 0) throw new Exception("one-element tuple holds 0");

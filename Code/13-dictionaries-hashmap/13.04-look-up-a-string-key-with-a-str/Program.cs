// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.4.1
(string, int)[] delivered = [("apples", 12), ("pears", 7), ("plums", 0)];
var stock = new Dictionary<string, int>();
foreach (var (item, count) in delivered)
    stock[item] = count;

if (stock.TryGetValue("apples", out var apples))
    Console.WriteLine($"apples: {apples}");
var name = "pears";
if (stock.TryGetValue(name, out var pears))
    Console.WriteLine($"{name}: {pears}");
var wanted = "kiwis";
if (stock.TryGetValue(wanted, out var kiwis))
    Console.WriteLine($"{wanted}: {kiwis}");
else
    Console.WriteLine($"{wanted}: not stocked");


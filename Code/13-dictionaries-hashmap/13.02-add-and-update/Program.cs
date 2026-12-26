// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.2.1
var stock = new Dictionary<string, int>
{
    ["apples"] = 12, ["pears"] = 7, ["plums"] = 0,
};

if (stock.TryGetValue("apples", out var old))
    Console.WriteLine($"apples: was {old}, now 20");
stock["apples"] = 20;
stock.Add("kiwis", 4);
Console.WriteLine("kiwis: new, now 4");
if (!stock.TryAdd("pears", 10))
    Console.WriteLine($"pears: already there, kept {stock["pears"]}");

foreach (var item in new[] { "apples", "kiwis", "pears", "plums" })
    Console.WriteLine($"    {item}: {stock[item]}");

// Watch out: Add on an existing key throws ArgumentException
try
{
    stock.Add("kiwis", 9);
    throw new Exception("Add should have thrown");
}
catch (ArgumentException) { }
if (stock["kiwis"] != 4) throw new Exception("the failed Add changed nothing");
// the indexer replaces silently
stock["kiwis"] = 9;
if (stock["kiwis"] != 9) throw new Exception("the indexer replaces");

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.1.1
HashSet<string> baking = ["John Smith", "Mary", "Sam", "Kim"];

var sheet = "John Smith, Mary, John Smith, Sam, Mary, Kim";
var fromSheet = sheet.Split(", ").ToHashSet();

List<string> sorted = [];
foreach (var name in baking)
    sorted.Add(name);
sorted.Sort(StringComparer.Ordinal);
Console.WriteLine($"baking: {string.Join(", ", sorted)}");
Console.WriteLine($"students: {baking.Count}");
var onSheet = sheet.Split(", ").Length;
Console.WriteLine($"sheet: {onSheet} names, {fromSheet.Count} students");

// Takeaway 3: == compares references; SetEquals compares the values
if (fromSheet == baking) throw new Exception("two sets are two objects");
if (!fromSheet.SetEquals(baking)) throw new Exception("same names both ways");
// Takeaway 2: UnionWith adds to what is already there, as extend does
fromSheet.UnionWith(["Alex", "Mary"]);
if (fromSheet.Count != 5) throw new Exception("UnionWith adds Alex only");
// Takeaway 5: new HashSet<string>(20) makes room for 20 values
var roomy = new HashSet<string>(20);
if (roomy.Count != 0 || roomy.EnsureCapacity(0) < 20)
    throw new Exception("capacity of at least 20");

// Watch out: a repeated value is dropped, with no exception
if (new HashSet<string> { "Mary", "Mary" }.Count != 1)
    throw new Exception("duplicate dropped");
// Watch out: a set that was only added to walks its values in the add order
if (string.Join(", ", baking) != "John Smith, Mary, Sam, Kim")
    throw new Exception("insertion order");
// Watch out: a set of double is fine in C#
HashSet<double> fees = [45.0, 60.0];
if (!fees.Contains(60.0)) throw new Exception("double in a set");

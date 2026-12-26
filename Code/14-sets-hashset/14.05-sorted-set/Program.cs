// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.5.1
int[] signUps = [301, 105, 210, 105];

var courses = new SortedSet<int>(signUps);
Console.WriteLine($"{signUps.Length} sign-ups, {courses.Count} courses");
// the tree walks its values in order, with no sort step
var index = 0;
foreach (var code in courses)
    Console.WriteLine($"    course {index++}: {code}");
Console.WriteLine($"lowest: {courses.Min}, highest: {courses.Max}");
// GetViewBetween includes both bounds, so 299 is the upper one
index = 0;
foreach (var code in courses.GetViewBetween(200, 299))
    Console.WriteLine($"    in the 200s {index++}: {code}");

// Takeaway 2: Min and Max of an empty SortedSet<int> are 0
var empty = new SortedSet<int>();
if (empty.Min != 0 || empty.Max != 0) throw new Exception("empty Min, Max");
// Takeaway 4: Add returns false for a code already there
var more = new SortedSet<int>(courses);
if (more.Add(105)) throw new Exception("Add 105 should be false");
// Watch out: GetViewBetween includes both bounds
if (courses.GetViewBetween(200, 301).Count != 2)
    throw new Exception("both bounds included");
// Watch out: a view with its bounds the wrong way round throws
var threw = false;
try { courses.GetViewBetween(300, 200); }
catch (ArgumentException) { threw = true; }
if (!threw) throw new Exception("reversed view should throw");
// Watch out: the view is live and sees a later Add
var view = more.GetViewBetween(200, 299);
more.Add(250);
if (view.Count != 2) throw new Exception("the view sees 250");
// Watch out: a SortedSet<double> compiles, and NaN sorts first
var prices = new SortedSet<double>([4.5, double.NaN, 7.25]);
if (!double.IsNaN(prices.Min)) throw new Exception("NaN sorts first");

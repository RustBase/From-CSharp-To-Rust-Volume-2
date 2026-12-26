// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.6.1
using System.Collections.Frozen;
using System.Collections.Immutable;

FrozenSet<string> allergens =
    new[] { "peanuts", "milk", "eggs" }.ToFrozenSet();
// the set has no order, so a sorted copy prints it
var listed = allergens.Order(StringComparer.Ordinal);
Console.WriteLine($"allergens: {string.Join(", ", listed)}");

string[] ingredients = ["flour", "eggs", "sugar", "milk"];
for (var index = 0; index < ingredients.Length; index++)
{
    var ingredient = ingredients[index];
    var found = IsAllergen(allergens, ingredient);
    var word = found ? "allergen" : "fine";
    Console.WriteLine($"    ingredient {index}: {ingredient}, {word}");
}

// Watch out: through ISet<string>, Add on a FrozenSet throws
var threw = false;
try { ((ISet<string>)allergens).Add("soy"); }
catch (NotSupportedException) { threw = true; }
if (!threw) throw new Exception("Add on a FrozenSet should throw");
// Watch out: ImmutableHashSet.Add returns a new set, the old one stays
var immutable = allergens.ToImmutableHashSet();
var withSoy = immutable.Add("soy");
if (immutable.Count != 3 || withSoy.Count != 4)
    throw new Exception("Add returns a new set");
// Watch out: an IReadOnlySet<T> view sees the owner's Add
var owner = new HashSet<string>(allergens);
IReadOnlySet<string> view = owner;
owner.Add("soy");
if (!view.Contains("soy")) throw new Exception("the view sees the change");

// the IReadOnlySet<string> parameter can only read the set
static bool IsAllergen(IReadOnlySet<string> allergens, string ingredient) =>
    allergens.Contains(ingredient);

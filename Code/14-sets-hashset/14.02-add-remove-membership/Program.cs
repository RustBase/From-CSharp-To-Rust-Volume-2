// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.2.1
{
    HashSet<string> baking = ["John Smith", "Mary", "Sam", "Kim"];

    foreach (var name in new[] { "Alex", "John Smith" })
    {
        if (baking.Add(name))
            Console.WriteLine($"    add {name}: added");
        else
            Console.WriteLine($"    add {name}: already signed up");
    }
    foreach (var name in new[] { "Sam", "Sam" })
    {
        if (baking.Remove(name))
            Console.WriteLine($"    remove {name}: removed");
        else
            Console.WriteLine($"    remove {name}: not signed up");
    }
    Console.WriteLine($"students: {baking.Count}");

    // Watch out: Remove inside a foreach over the same set runs; Add throws
    HashSet<string> knifeSkills = ["Mary", "Kim", "Alex"];
    foreach (var name in knifeSkills)
    {
        if (name.StartsWith('A'))
            knifeSkills.Remove(name);
    }
    if (knifeSkills.Count != 2) throw new Exception("Remove during foreach runs");
    try
    {
        foreach (var name in knifeSkills)
            knifeSkills.Add(name + " (late)");
        throw new Exception("Add during foreach should throw");
    }
    catch (InvalidOperationException) { }
    // Watch out: RemoveWhere is the counterpart of retain
    HashSet<string> knifeAgain = ["Mary", "Kim", "Alex"];
    knifeAgain.RemoveWhere(name => name.StartsWith('A'));
    if (knifeAgain.Contains("Alex")) throw new Exception("RemoveWhere drops Alex");
    // Watch out: Add keeps the value already there and drops the new one
    var first = new string(['M', 'a', 'r', 'y']);
    var second = new string(['M', 'a', 'r', 'y']);
    var seen = new HashSet<string>();
    if (!seen.Add(first) || seen.Add(second)) throw new Exception("second Add");
    if (!seen.TryGetValue("Mary", out var kept) || !ReferenceEquals(kept, first))
        throw new Exception("first kept");
}

// Code 14.2.3
{
    HashSet<string> baking = ["Alex", "John Smith", "Kim", "Mary"];

    foreach (var name in new[] { "Mary", "Sam" })
    {
        if (baking.Contains(name))
            Console.WriteLine($"    {name} at the door: on the list");
        else
            Console.WriteLine($"    {name} at the door: not on the list");
    }
    List<string> sorted = [];
    foreach (var name in baking)
        sorted.Add(name);
    sorted.Sort(StringComparer.Ordinal);
    Console.WriteLine($"baking: {string.Join(", ", sorted)}");
}

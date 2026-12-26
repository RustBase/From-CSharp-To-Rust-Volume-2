// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.10.1
{
    (string Supplier, string Item)[] deliveries =
        [("Orchard", "apples"), ("Hedgerow", "plums"), ("Orchard", "pears")];

    var suppliers = new Dictionary<string, List<string>>();
    foreach (var (supplier, item) in deliveries)
    {
        // create the inner list the first time
        if (!suppliers.TryGetValue(supplier, out var items))
        {
            items = [];
            suppliers[supplier] = items;
        }
        items.Add(item);
    }
    // the list is a reference type: changing it changes the map
    if (suppliers.TryGetValue("Hedgerow", out var hedgerow))
        hedgerow.Add("damsons");
    foreach (var name in new[] { "Hedgerow", "Orchard" })
        Console.WriteLine($"    {name}: {string.Join(", ", suppliers[name])}");

    // Watch out: an emptied inner list stays in the dictionary
    suppliers["Orchard"].Clear();
    if (suppliers.Count != 2) throw new Exception("empty list stays");
}

// Code 13.10.3
{
    var suppliers = new Dictionary<string, List<string>>
    {
        ["Orchard"] = ["apples", "pears"],
        ["Hedgerow"] = ["plums", "damsons"],
    };
    // null if either the supplier or the item is missing
    var second = suppliers.GetValueOrDefault("Orchard")?.ElementAtOrDefault(1);
    Console.WriteLine($"Orchard's second item: {second ?? "none"}");
    var missing = suppliers.GetValueOrDefault("Fenland")?.ElementAtOrDefault(0);
    Console.WriteLine($"Fenland's first item: {missing ?? "none"}");

    // Takeaway 4: the indexer throws for a missing key
    var threw = false;
    try { _ = suppliers["Fenland"]; }
    catch (KeyNotFoundException) { threw = true; }
    if (!threw) throw new Exception("indexer should throw");
}

// Code 13.10.5
{
    var suppliers = new Dictionary<string, List<string>>
    {
        ["Orchard"] = ["apples", "pears"],
        ["Hedgerow"] = ["plums", "damsons"],
    };
    // two references into the same dictionary at once
    var from = suppliers["Orchard"];
    var to = suppliers["Hedgerow"];
    to.Add(from[^1]);
    from.RemoveAt(from.Count - 1);
    foreach (var name in new[] { "Hedgerow", "Orchard" })
        Console.WriteLine($"    {name}: {string.Join(", ", suppliers[name])}");
}

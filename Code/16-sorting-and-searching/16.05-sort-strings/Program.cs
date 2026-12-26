// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 16.5.1
// This project keeps culture data (no InvariantGlobalization), so the
// culture checks below run; every printed line is ordinal.
using System.Globalization;

{
    string[] names = ["Mary", "John Smith", "sam", "Kim", "alex"];

    // by character code: every capital letter before every small one
    var ordinal = names.Order(StringComparer.Ordinal).ToList();
    Console.WriteLine($"ordinal: {string.Join(", ", ordinal)}");

    // Takeaway 4: a named culture's order, checked but not printed
    var americanOrder = StringComparer.Create(CultureInfo.GetCultureInfo("en-US"), false);
    var byCulture = names.Order(americanOrder).ToList();
    if (string.Join(", ", byCulture) != "alex, John Smith, Kim, Mary, sam")
        throw new Exception("en-US order");
    // Watch out: List<string>.Sort() with no comparer uses the current culture
    var defaultSort = names.ToList();
    defaultSort.Sort();
    var cultureSort = names.ToList();
    cultureSort.Sort(StringComparer.CurrentCulture);
    if (!defaultSort.SequenceEqual(cultureSort))
        throw new Exception("List<string>.Sort() is culture-aware");
    // Watch out: Swedish puts Å after Z, English before
    var swedish = CultureInfo.GetCultureInfo("sv-SE").CompareInfo;
    if (swedish.Compare("Åsa", "Zoe") <= 0) throw new Exception("sv-SE");
    var american = CultureInfo.GetCultureInfo("en-US").CompareInfo;
    if (american.Compare("Åsa", "Zoe") >= 0) throw new Exception("en-US");
}

// Code 16.5.3
{
    string[] names = ["Mary", "John Smith", "sam", "Kim", "alex"];

    // ordinal, with case folded away
    var ignoringCase = names.Order(StringComparer.OrdinalIgnoreCase).ToList();
    Console.WriteLine($"ignoring case: {string.Join(", ", ignoringCase)}");

    // Watch out: OrdinalIgnoreCase upper-cases, so _ sorts after letters
    var handles = new[] { "Evan", "eva_r" }
        .Order(StringComparer.OrdinalIgnoreCase).ToList();
    if (handles[0] != "Evan") throw new Exception("OrdinalIgnoreCase");
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.4.1
{
    HashSet<string> baking = ["John Smith", "Mary", "Sam", "Kim"];
    HashSet<string> knifeSkills = ["Mary", "Kim", "Alex"];

    var both = new HashSet<string>(baking);
    both.IntersectWith(knifeSkills);
    var school = new HashSet<string>(baking);
    school.UnionWith(knifeSkills);
    var onlyBaking = new HashSet<string>(baking);
    onlyBaking.ExceptWith(knifeSkills);
    var exactlyOne = new HashSet<string>(baking);
    exactlyOne.SymmetricExceptWith(knifeSkills);

    Console.WriteLine($"both classes: {Joined(both)}");
    Console.WriteLine($"either class: {Joined(school)}");
    Console.WriteLine($"only Baking: {Joined(onlyBaking)}");
    Console.WriteLine($"exactly one class: {Joined(exactlyOne)}");

    // the *With methods changed only the copies
    if (baking.Count != 4 || knifeSkills.Count != 3)
        throw new Exception("the inputs are unchanged");
    // UnionWith on its own line changes the set it is called on
    var grown = new HashSet<string>(baking);
    grown.UnionWith(knifeSkills);
    if (grown.Count != 5) throw new Exception("UnionWith changes its target");
}

// Code 14.4.3
{
    HashSet<string> baking = ["John Smith", "Mary", "Sam", "Kim"];
    HashSet<string> knifeSkills = ["Mary", "Kim", "Alex"];
    var school = new HashSet<string>(baking);
    school.UnionWith(knifeSkills);

    var within = knifeSkills.IsSubsetOf(school) ? "yes" : "no";
    Console.WriteLine($"Knife Skills within the school: {within}");
    var covers = school.IsSupersetOf(baking) ? "yes" : "no";
    Console.WriteLine($"school covers Baking: {covers}");
    var share = baking.Overlaps(knifeSkills) ? "yes" : "no";
    Console.WriteLine($"Baking and Knife Skills share students: {share}");

    if (baking.IsSubsetOf(knifeSkills)) throw new Exception("not a subset");
    if (!baking.IsSubsetOf(baking)) throw new Exception("its own subset");
}

// Code 14.4.5
{
    HashSet<string> baking = ["John Smith", "Mary", "Sam", "Kim"];
    HashSet<string> knifeSkills = ["Mary", "Kim", "Alex"];

    List<string> onlyKnife = [];
    foreach (var name in knifeSkills.Except(baking))
        onlyKnife.Add(name);
    onlyKnife.Sort(StringComparer.Ordinal);
    Console.WriteLine($"only Knife Skills: {string.Join(", ", onlyKnife)}");

    // Watch out: LINQ keeps the order of the first sequence
    if (string.Join(", ", baking.Union(knifeSkills))
        != "John Smith, Mary, Sam, Kim, Alex")
        throw new Exception("Union order");
    if (string.Join(", ", baking.Intersect(knifeSkills)) != "Mary, Kim")
        throw new Exception("Intersect order");
    // Watch out: a query kept in a variable reads the set when it runs
    var bakingCopy = new HashSet<string>(baking);
    var inBoth = bakingCopy.Intersect(knifeSkills);
    bakingCopy.Add("Alex");
    if (string.Join(", ", inBoth) != "Mary, Kim, Alex")
        throw new Exception("the query sees the later Add");
}

static string Joined(HashSet<string> names)
{
    List<string> sorted = [];
    foreach (var name in names)
        sorted.Add(name);
    sorted.Sort(StringComparer.Ordinal);
    return string.Join(", ", sorted);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.12.1
{
    var commands = new Dictionary<string, Action>
    {
        ["open"] = Open,
        ["close"] = Close,
    };
    foreach (var command in new[] { "open", "refund", "close" })
    {
        if (commands.TryGetValue(command, out var handler))
            handler();
        else
            Console.WriteLine($"    unknown command: {command}");
    }

    // Watch out: the indexer throws for an unknown command
    var threw = false;
    try { commands["refund"](); }
    catch (KeyNotFoundException) { threw = true; }
    if (!threw) throw new Exception("indexer should throw");
}

// Code 13.12.3
{
    var till = "Till 2";
    var commands = new Dictionary<string, Action>
    {
        // lambdas that capture till
        ["open"] = () => Console.WriteLine($"    {till} opened"),
        ["close"] = () => Console.WriteLine($"    {till} closed"),
    };
    foreach (var command in new[] { "open", "close" })
    {
        if (commands.TryGetValue(command, out var handler))
            handler();
    }

    // Takeaway 3: one Action type holds a method group and a lambda alike
    commands["shut"] = Close;
    if (commands.Count != 3) throw new Exception("three commands");
}

static void Open() => Console.WriteLine("    till opened");
static void Close() => Console.WriteLine("    till closed");

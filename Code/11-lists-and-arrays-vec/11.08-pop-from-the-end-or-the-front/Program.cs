// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.8.1
{
    List<int> steps = [4200, 8100, 6500, 12000, 3900, 7700, 9800];

    // read the last day, then remove it
    var last = steps[^1];
    steps.RemoveAt(steps.Count - 1);
    Console.WriteLine($"popped: {last}");
    // read the first day, then remove it; the rest shift down by one
    var first = steps[0];
    steps.RemoveAt(0);
    Console.WriteLine($"removed first: {first}");
    Console.WriteLine($"left: [{string.Join(", ", steps)}]");

    byte undo = 0;
    while (steps.Count > 0)
    {
        var day = steps[^1];
        steps.RemoveAt(steps.Count - 1);
        Console.WriteLine($"    undo {undo}: {day}");
        undo++;
    }
    if (steps.Count == 0)
        Console.WriteLine("nothing left to pop");

    // Watch out: on an empty list, steps[^1] and RemoveAt(0) throw
    try
    {
        _ = steps[^1];
        throw new Exception("expected ArgumentOutOfRangeException");
    }
    catch (ArgumentOutOfRangeException) { }
    try
    {
        steps.RemoveAt(0);
        throw new Exception("expected ArgumentOutOfRangeException");
    }
    catch (ArgumentOutOfRangeException) { }
    // Watch out: Stack<T>.Pop on an empty stack throws
    var stack = new Stack<int>([4200]);
    if (stack.Pop() != 4200) throw new Exception("Pop");
    try
    {
        stack.Pop();
        throw new Exception("expected InvalidOperationException");
    }
    catch (InvalidOperationException) { }
}

// Code 11.8.3
{
    var queue = new LinkedList<string>();
    queue.AddLast("Mary");
    queue.AddLast("Sam");
    // a booking puts John Smith at the front
    queue.AddFirst("John Smith");
    Console.WriteLine($"waiting: {string.Join(", ", queue)}");

    var next = queue.First!.Value;
    queue.RemoveFirst();
    Console.WriteLine($"on the treadmill: {next}");
    var gaveUp = queue.Last!.Value;
    queue.RemoveLast();
    Console.WriteLine($"gave up waiting: {gaveUp}");
    Console.WriteLine($"waiting: {string.Join(", ", queue)}");

    // Watch out: Dequeue on an empty Queue<T> throws
    var line = new Queue<string>(["Mary"]);
    if (line.Dequeue() != "Mary") throw new Exception("Dequeue");
    try
    {
        line.Dequeue();
        throw new Exception("expected InvalidOperationException");
    }
    catch (InvalidOperationException) { }
    // Watch out: an empty LinkedList<T> has First == null
    if (new LinkedList<string>().First is not null) throw new Exception("First");
}

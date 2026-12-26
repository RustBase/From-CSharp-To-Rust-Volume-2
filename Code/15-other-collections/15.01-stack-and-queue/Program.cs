// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.1.1
{
    var dock = new Stack<string>();
    dock.Push("P1");
    dock.Push("P2");
    dock.Push("P3");
    Console.WriteLine($"pallets on the dock: {dock.Count}");

    // Peek looks at the top pallet and leaves it on the stack
    Console.WriteLine($"top pallet: {dock.Peek()}");
    byte unload = 0;
    while (dock.TryPop(out var pallet))
    {
        Console.WriteLine($"    unload {unload}: {pallet}");
        unload++;
    }
    if (!dock.TryPop(out _))
        Console.WriteLine("dock empty: nothing to unload");

    // Takeaway 4: Pop and Peek on an empty stack throw
    try
    {
        dock.Pop();
        throw new Exception("Pop on an empty stack should throw");
    }
    catch (InvalidOperationException) { }
    try
    {
        dock.Peek();
        throw new Exception("Peek on an empty stack should throw");
    }
    catch (InvalidOperationException) { }

    // Watch out: foreach over a Stack<T> starts at the top
    var pallets = new Stack<string>(["P1", "P2", "P3"]);
    if (string.Join(" ", pallets) != "P3 P2 P1")
        throw new Exception("a stack lists top first");
    // Watch out: Pop returns the item itself
    string top = pallets.Pop();
    if (top != "P3") throw new Exception("Pop returns P3");
}

// Code 15.1.3
{
    var gate = new Queue<string>();
    gate.Enqueue("T-101");
    gate.Enqueue("T-102");
    gate.Enqueue("T-103");
    Console.WriteLine($"trucks at the gate: {gate.Count}");

    // Peek looks at the next truck and leaves it in the queue
    Console.WriteLine($"next truck: {gate.Peek()}");
    byte serve = 0;
    while (gate.TryDequeue(out var truck))
    {
        Console.WriteLine($"    serve {serve}: {truck}");
        serve++;
    }
    if (!gate.TryDequeue(out _))
        Console.WriteLine("gate empty: no truck waiting");

    // Takeaway 4: Dequeue and Peek on an empty queue throw
    try
    {
        gate.Dequeue();
        throw new Exception("Dequeue on an empty queue should throw");
    }
    catch (InvalidOperationException) { }
    try
    {
        gate.Peek();
        throw new Exception("Peek on an empty queue should throw");
    }
    catch (InvalidOperationException) { }

    // Watch out: List<T>.RemoveAt(0) as a queue moves the rest down
    List<string> line = ["T-101", "T-102", "T-103"];
    var first = line[0];
    line.RemoveAt(0);
    if (first != "T-101" || line[0] != "T-102")
        throw new Exception("RemoveAt(0) takes the front");
}

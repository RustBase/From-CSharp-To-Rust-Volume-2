// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.2.1
{
    var jobs = new PriorityQueue<string, byte>();
    jobs.Enqueue("restock", 3);
    jobs.Enqueue("repair forklift", 1);
    jobs.Enqueue("ship order 17", 2);

    // TryPeek looks at the most urgent job and leaves it in the queue
    if (jobs.TryPeek(out var next, out var nextUrgency))
        Console.WriteLine($"next job: {next} ({nextUrgency})");
    Console.WriteLine("most urgent first:");
    byte turn = 0;
    while (jobs.TryDequeue(out var job, out var urgency))
    {
        Console.WriteLine($"    turn {turn}: {job} ({urgency})");
        turn++;
    }

    // Takeaway 4: Dequeue on an empty priority queue throws
    try
    {
        jobs.Dequeue();
        throw new Exception("Dequeue on an empty queue should throw");
    }
    catch (InvalidOperationException) { }

    // Watch out: an (urgency, sequence) priority keeps arrival order
    var ties = new PriorityQueue<string, (byte Urgency, int Sequence)>();
    ties.Enqueue("restock", (2, 0));
    ties.Enqueue("ship order 17", (2, 1));
    ties.Enqueue("count stock", (2, 2));
    if (ties.Dequeue() != "restock") throw new Exception("sequence 0 first");
    if (ties.Dequeue() != "ship order 17") throw new Exception("sequence 1");
    if (ties.Dequeue() != "count stock") throw new Exception("sequence 2");

    // Watch out: a double priority compiles, and NaN comes out first
    var decimals = new PriorityQueue<string, double>();
    decimals.Enqueue("restock", 2.5);
    decimals.Enqueue("repair forklift", double.NaN);
    if (decimals.Dequeue() != "repair forklift")
        throw new Exception("NaN priority comes out first");
}

// Code 15.2.3
{
    var byLargest = Comparer<byte>.Create((left, right) => right.CompareTo(left));
    var jobs = new PriorityQueue<string, byte>(byLargest);
    jobs.Enqueue("restock", 3);
    jobs.Enqueue("repair forklift", 1);
    jobs.Enqueue("ship order 17", 2);

    Console.WriteLine("least urgent first:");
    byte turn = 0;
    while (jobs.TryDequeue(out var job, out var urgency))
    {
        Console.WriteLine($"    turn {turn}: {job} ({urgency})");
        turn++;
    }
}

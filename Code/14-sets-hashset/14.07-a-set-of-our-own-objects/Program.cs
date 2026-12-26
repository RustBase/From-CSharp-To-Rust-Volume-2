// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.7.1
{
    Student[] signUps =
        [new("John Smith", 2), new("Mary", 1), new("John Smith", 2)];

    var students = new HashSet<Student>();
    for (var index = 0; index < signUps.Length; index++)
    {
        var student = signUps[index];
        var added = students.Add(student);
        var word = added ? "added" : "already signed up";
        Console.WriteLine($"    sign-up {index}: {student.Name}, {word}");
    }
    Console.WriteLine($"{signUps.Length} sign-ups, {students.Count} students");

    // Watch out: a class without Equals and GetHashCode counts John twice
    StudentClass[] classSignUps =
        [new("John Smith", 2), new("Mary", 1), new("John Smith", 2)];
    if (classSignUps.ToHashSet().Count != 3)
        throw new Exception("a class compares by reference");
    // Watch out: a record with a double field goes into a HashSet
    var graded = new HashSet<GradedStudent>
    {
        new("Mary", 1, 4.5), new("Mary", 1, 4.5),
    };
    if (graded.Count != 1) throw new Exception("one graded student");
}

// Code 14.7.3
{
    var students = new HashSet<Student>
    {
        new("John Smith", 2),
        new("Mary", 1),
    };
    // equal means every field is equal, so year 3 is another student
    (string Name, int Year)[] queries =
        [("John Smith", 2), ("John Smith", 3), ("Sam", 1)];
    for (var index = 0; index < queries.Length; index++)
    {
        var (name, year) = queries[index];
        var found = students.Contains(new Student(name, year));
        var word = found ? "signed up" : "not signed up";
        Console.WriteLine($"    query {index}: {name}, year {year}, {word}");
    }

    // Takeaway 4: the record's == compares every field
    if (new Student("Mary", 1) != new Student("Mary", 1))
        throw new Exception("same fields, equal");
    if (new Student("Mary", 1) == new Student("Mary", 2))
        throw new Exception("another year, not equal");
}

record Student(string Name, int Year);

record GradedStudent(string Name, int Year, double Grade);

class StudentClass(string name, int year)
{
    public string Name { get; } = name;
    public int Year { get; } = year;
}

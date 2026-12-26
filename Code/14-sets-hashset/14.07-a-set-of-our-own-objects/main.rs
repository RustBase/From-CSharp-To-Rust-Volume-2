// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.7.2
use std::collections::HashSet;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Student {
    name: String,
    year: u8,
}

fn main() {
    let sign_ups = [
        Student { name: String::from("John Smith"), year: 2 },
        Student { name: String::from("Mary"), year: 1 },
        Student { name: String::from("John Smith"), year: 2 },
    ];

    let mut students = HashSet::new();
    for (index, student) in sign_ups.iter().enumerate() {
        let added = students.insert(student.clone());
        let word = if added { "added" } else { "already signed up" };
        println!("    sign-up {index}: {}, {word}", student.name);
    }
    println!("{} sign-ups, {} students", sign_ups.len(), students.len());

    // Takeaway 3: a loop over the array by value moves each student in
    let mut moved = HashSet::new();
    for student in sign_ups {
        moved.insert(student);
    }
    assert!(moved == students);

    look_up_students();
}

// Code 14.7.4
fn look_up_students() {
    let students = HashSet::from([
        Student { name: String::from("John Smith"), year: 2 },
        Student { name: String::from("Mary"), year: 1 },
    ]);
    // equal means every field is equal, so year 3 is another student
    let queries = [("John Smith", 2), ("John Smith", 3), ("Sam", 1)];
    for (index, (name, year)) in queries.into_iter().enumerate() {
        let query = Student { name: String::from(name), year };
        let found = students.contains(&query);
        let word = if found { "signed up" } else { "not signed up" };
        println!("    query {index}: {name}, year {year}, {word}");
    }

    // Takeaway 4: the derived == compares every field
    let mary = Student { name: String::from("Mary"), year: 1 };
    let mary_again = Student { name: String::from("Mary"), year: 1 };
    let mary_later = Student { name: String::from("Mary"), year: 2 };
    assert!(mary == mary_again);
    assert!(mary != mary_later);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 11.14.2
fn main() {
    let line = "Mary 4200 8100 6500";
    let roster = "John Smith,Mary,Sam";

    // on whitespace
    let words: Vec<&str> = line.split_whitespace().collect();
    println!("words: {}", words.join(" | "));
    // on a separator
    let names: Vec<&str> = roster.split(',').collect();
    println!("names: {}", names.join(" | "));
    // at most two parts: the name, then the rest
    let parts: Vec<&str> = line.splitn(2, ' ').collect();
    println!("name, then counts: {}", parts.join(" | "));

    // Takeaway 1: four words, and "John Smith" stayed one name
    assert_eq!(words.len(), 4);
    assert_eq!(names[0], "John Smith");
    // Takeaway 2: the pieces are views into line, not copies
    assert_eq!(words[0].as_ptr(), line.as_ptr());
    // Takeaway 3: the second part kept its spaces
    assert_eq!(parts[1], "4200 8100 6500");
    // Watch out: split_whitespace drops empty entries, split(' ') keeps them
    let typo = "Mary  4200";
    let by_whitespace: Vec<&str> = typo.split_whitespace().collect();
    assert_eq!(by_whitespace, ["Mary", "4200"]);
    let by_space: Vec<&str> = typo.split(' ').collect();
    assert_eq!(by_space, ["Mary", "", "4200"]);
    // Watch out: a trailing separator gives a trailing empty piece
    let trailing: Vec<&str> = "John Smith,Mary,".split(',').collect();
    assert_eq!(trailing, ["John Smith", "Mary", ""]);

    read_lines();
    join_back();
}

// Code 11.14.4
fn read_lines() {
    let log = "Mary 4200 8100\r\nSam 3900 7700\r\n";

    // lines() splits on \n and removes a \r before it
    for (index, entry) in log.lines().enumerate() {
        println!("    line {index}: {entry}");
    }

    // Takeaway 4: two lines, no \r left, no empty third line
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines, ["Mary 4200 8100", "Sam 3900 7700"]);
}

// Code 11.14.6
fn join_back() {
    let members = ["John Smith", "Mary", "Sam"];
    let steps: Vec<u32> = vec![4200, 8100, 6500];

    println!("members: {}", members.join(", "));
    // join needs strings, so the numbers become strings first
    let mut texts: Vec<String> = Vec::new();
    for day in &steps {
        texts.push(day.to_string());
    }
    println!("steps: {}", texts.join(" + "));

    // Takeaway 6: concat joins with no separator
    assert_eq!(["Mary", "Sam"].concat(), "MarySam");
    assert_eq!(members.concat(), members.join(""));
    // Watch out: one item gives no separator, an empty list gives ""
    assert_eq!(["Mary"].join(", "), "Mary");
    let nobody: Vec<&str> = Vec::new();
    assert_eq!(nobody.join(", "), "");
}

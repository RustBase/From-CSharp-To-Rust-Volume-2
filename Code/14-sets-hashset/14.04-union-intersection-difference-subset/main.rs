// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 14.4.2
use std::collections::{BTreeSet, HashSet};

fn joined(names: &HashSet<&str>) -> String {
    let mut sorted = Vec::new();
    for name in names {
        sorted.push(*name);
    }
    sorted.sort();
    sorted.join(", ")
}

fn main() {
    let baking = HashSet::from(["John Smith", "Mary", "Sam", "Kim"]);
    let knife_skills = HashSet::from(["Mary", "Kim", "Alex"]);

    let both = &baking & &knife_skills;
    let school = &baking | &knife_skills;
    let only_baking = &baking - &knife_skills;
    let exactly_one = &baking ^ &knife_skills;

    println!("both classes: {}", joined(&both));
    println!("either class: {}", joined(&school));
    println!("only Baking: {}", joined(&only_baking));
    println!("exactly one class: {}", joined(&exactly_one));

    // Takeaway 1: the operators leave both inputs as they were
    assert_eq!(baking.len(), 4);
    assert_eq!(knife_skills.len(), 3);
    // Takeaway 2: difference is one-sided
    assert_eq!(&knife_skills - &baking, HashSet::from(["Alex"]));
    // Takeaway 5: extend and retain change a set in place
    let mut everyone = baking.clone();
    everyone.extend(&knife_skills);
    assert_eq!(everyone, school);
    let mut in_both = baking.clone();
    in_both.retain(|name| knife_skills.contains(name));
    assert_eq!(in_both, both);
    let mut baking_only = baking.clone();
    baking_only.retain(|name| !knife_skills.contains(name));
    assert_eq!(baking_only, only_baking);
    // Watch out: a BTreeSet's set operations come out sorted
    let mut sorted_baking: BTreeSet<&str> = BTreeSet::new();
    sorted_baking.extend(&baking);
    let mut sorted_knife: BTreeSet<&str> = BTreeSet::new();
    sorted_knife.extend(&knife_skills);
    let mut in_order = Vec::new();
    for name in sorted_baking.union(&sorted_knife) {
        in_order.push(*name);
    }
    assert_eq!(in_order, ["Alex", "John Smith", "Kim", "Mary", "Sam"]);

    subsets();
    walk_a_result();
}

// Code 14.4.4
fn subsets() {
    let baking = HashSet::from(["John Smith", "Mary", "Sam", "Kim"]);
    let knife_skills = HashSet::from(["Mary", "Kim", "Alex"]);
    let school = &baking | &knife_skills;

    let within = if knife_skills.is_subset(&school) { "yes" } else { "no" };
    println!("Knife Skills within the school: {within}");
    let covers = if school.is_superset(&baking) { "yes" } else { "no" };
    println!("school covers Baking: {covers}");
    let share = if baking.is_disjoint(&knife_skills) { "no" } else { "yes" };
    println!("Baking and Knife Skills share students: {share}");

    // Takeaway 3: Baking is not within Knife Skills, and a set is its own subset
    assert!(!baking.is_subset(&knife_skills));
    assert!(baking.is_subset(&baking));
    // Takeaway 3: two sets with nothing in common are disjoint
    let pastry = HashSet::from(["Sam"]);
    assert!(pastry.is_disjoint(&knife_skills));
}

// Code 14.4.6
fn walk_a_result() {
    let baking = HashSet::from(["John Smith", "Mary", "Sam", "Kim"]);
    let knife_skills = HashSet::from(["Mary", "Kim", "Alex"]);

    let mut only_knife = Vec::new();
    for name in knife_skills.difference(&baking) {
        only_knife.push(*name);
    }
    only_knife.sort();
    println!("only Knife Skills: {}", only_knife.join(", "));

    // Takeaway 4: the methods give the same values as the operators
    let mut shared = HashSet::new();
    for name in baking.intersection(&knife_skills) {
        shared.insert(*name);
    }
    assert_eq!(shared, &baking & &knife_skills);
    let mut either = HashSet::new();
    either.extend(baking.union(&knife_skills));
    assert_eq!(either, &baking | &knife_skills);
    let mut one = HashSet::new();
    one.extend(baking.symmetric_difference(&knife_skills));
    assert_eq!(one, &baking ^ &knife_skills);
    assert_eq!(baking.len(), 4);
}

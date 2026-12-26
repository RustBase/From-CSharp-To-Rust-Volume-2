// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.9.2
// the change goes through this function, which then calls the handler
fn add_item(list: &mut Vec<String>, item: &str,
            on_change: &mut impl FnMut(&str, usize)) {
    list.push(item.to_string());
    on_change(item, list.len() - 1);
}

fn main() {
    let mut pick_list = Vec::new();
    // one subscriber, a closure that prints each change
    let mut log = |item: &str, index: usize| {
        println!("added {item} at {index}");
    };
    add_item(&mut pick_list, "gloves", &mut log);
    add_item(&mut pick_list, "tape", &mut log);
    println!("pick list: {}", pick_list.join(", "));

    // Watch out: a change made around the function calls no handler
    let mut count = 0;
    let mut counter = |_: &str, _: usize| count += 1;
    let mut other = vec!["gloves".to_string()];
    add_item(&mut other, "tape", &mut counter);
    other.push("rope".to_string());
    assert_eq!(count, 1);
    assert_eq!(other, ["gloves", "tape", "rope"]);

    several_subscribers();
}

// Code 15.9.4
fn remove_at(list: &mut Vec<&str>, index: usize,
             handlers: &mut [Box<dyn FnMut(&str, usize)>]) {
    let item = list.remove(index);
    // every subscriber, in the order they were added
    for handler in handlers {
        handler(item, index);
    }
}

fn several_subscribers() {
    let mut pick_list = vec!["gloves", "tape", "box cutter"];
    let mut handlers: Vec<Box<dyn FnMut(&str, usize)>> = Vec::new();
    handlers.push(Box::new(|item: &str, index: usize| {
        println!("removed {item} at {index}");
    }));
    let mut changes = 0;
    handlers.push(Box::new(move |_: &str, _: usize| {
        changes += 1;
        println!("changes seen by the counter: {changes}");
    }));
    remove_at(&mut pick_list, 0, &mut handlers);
    remove_at(&mut pick_list, 0, &mut handlers);
    println!("pick list: {}", pick_list.join(", "));

    // Takeaway 4: the move closure counted its own copy
    assert_eq!(changes, 0);
    assert_eq!(handlers.len(), 2);
}

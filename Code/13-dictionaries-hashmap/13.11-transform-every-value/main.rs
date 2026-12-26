// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.11.2
use std::collections::HashMap;

fn main() {
    let prices: HashMap<&str, u32> =
        HashMap::from([("apples", 120), ("pears", 150), ("plums", 90)]);

    // a new map with the same keys; prices is only read
    let mut raised: HashMap<&str, u32> = HashMap::new();
    for (item, price) in &prices {
        raised.insert(*item, price * 110 / 100);
    }
    for item in ["apples", "pears", "plums"] {
        println!("    {item}: was {}, now {}", prices[item], raised[item]);
    }

    // Takeaway 1: the old map is unchanged
    assert_eq!(prices["apples"], 120);
    assert_eq!(raised.len(), prices.len());
    // Takeaway 3: a new map may hold another value type
    let mut labels: HashMap<&str, String> = HashMap::new();
    for (item, price) in &raised {
        labels.insert(*item, format!("{price} cents"));
    }
    assert_eq!(labels["plums"], "99 cents");
    // Watch out: divide last, or the cents are lost
    let cents: u32 = 125;
    assert_eq!(cents * 110 / 100, 137);
    assert_eq!(cents / 100 * 110, 110);
    // Watch out: keys that become equal merge into one entry
    let typed = HashMap::from([("plums", 1), ("PLUMS", 2)]);
    let mut lowered: HashMap<String, u32> = HashMap::new();
    for (item, count) in &typed {
        lowered.insert(item.to_lowercase(), *count);
    }
    assert_eq!(lowered.len(), 1);

    change_in_place(&raised);
}

// Code 13.11.4
fn change_in_place(raised: &HashMap<&str, u32>) {
    let mut prices: HashMap<&str, u32> =
        HashMap::from([("apples", 120), ("pears", 150), ("plums", 90)]);

    // values_mut lends each value, to change where it lives
    for price in prices.values_mut() {
        *price = *price * 110 / 100;
    }
    for item in ["apples", "pears", "plums"] {
        println!("    {item}: {}", prices[item]);
    }

    // Takeaway 2: the same result as the new map
    assert_eq!(&prices, raised);
    // Takeaway 4: iter_mut lends the key too, read-only
    for (item, price) in prices.iter_mut() {
        if *item == "plums" {
            *price += 1;
        }
    }
    assert_eq!(prices["plums"], 100);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.9.2
use std::collections::HashMap;

fn main() {
    let morning = HashMap::from([("apples", 12), ("pears", 7)]);
    let afternoon = HashMap::from([("pears", 5), ("plums", 4)]);

    // extend inserts every pair, so the later value wins
    let mut latest: HashMap<&str, u32> = morning.clone();
    latest.extend(&afternoon);
    let mut total = morning.clone();
    let mut first = morning.clone();
    for (item, kilos) in &afternoon {
        // the two values are added
        *total.entry(*item).or_insert(0) += kilos;
        // or_insert does nothing when the key is there
        first.entry(*item).or_insert(*kilos);
    }
    for item in ["apples", "pears", "plums"] {
        println!(
            "    {item}: latest {}, total {}, first {}",
            latest[item], total[item], first[item]
        );
    }

    // Takeaways 1 to 3: pears 5, 12 and 7
    assert_eq!(latest["pears"], 5);
    assert_eq!(total["pears"], 12);
    assert_eq!(first["pears"], 7);
    // Takeaway 4: the originals are unchanged
    assert_eq!(morning["pears"], 7);
    assert_eq!(afternoon.len(), 2);
    // Watch out: insert reports the value it replaced
    let mut checked = morning.clone();
    let mut replaced = Vec::new();
    for (item, kilos) in &afternoon {
        if let Some(old) = checked.insert(*item, *kilos) {
            replaced.push((*item, old));
        }
    }
    assert_eq!(replaced, [("pears", 7)]);
    assert_eq!(checked, latest);
    // extend with the map itself moves it in and gives the same result
    let mut owned = morning.clone();
    owned.extend(afternoon);
    assert_eq!(owned, latest);

    invert_a_dictionary();
    invert_when_values_repeat();
}

// Code 13.9.4
fn invert_a_dictionary() {
    let prices: HashMap<&str, u32> =
        HashMap::from([("apples", 120), ("pears", 150), ("plums", 90)]);

    // swap each pair: the old value becomes the key
    let mut by_price: HashMap<u32, &str> = HashMap::new();
    for (item, price) in &prices {
        by_price.insert(*price, *item);
    }
    println!("150 cents buys: {}", by_price[&150]);
    for price in [90, 120, 150] {
        println!("    {price} cents: {}", by_price[&price]);
    }

    // Takeaway 5: one entry per price, and a missing price is None
    assert_eq!(by_price.len(), prices.len());
    assert_eq!(by_price.get(&100), None);
    // Watch out: a repeated value drops a key without a word
    let mut with_kiwis = prices.clone();
    with_kiwis.insert("kiwis", 120);
    let mut lossy: HashMap<u32, &str> = HashMap::new();
    for (item, price) in &with_kiwis {
        lossy.insert(*price, *item);
    }
    assert_eq!(with_kiwis.len(), 4);
    assert_eq!(lossy.len(), 3);
    let survivor = lossy[&120];
    assert!(survivor == "apples" || survivor == "kiwis");
}

// Code 13.9.6
fn invert_when_values_repeat() {
    let prices: HashMap<&str, u32> = HashMap::from([
        ("apples", 120), ("pears", 150), ("plums", 90), ("kiwis", 120),
    ]);

    // each price gets a list, created the first time it is seen
    let mut items_at: HashMap<u32, Vec<&str>> = HashMap::new();
    for (item, price) in &prices {
        items_at.entry(*price).or_default().push(*item);
    }
    for price in [90, 120, 150] {
        if let Some(items) = items_at.get_mut(&price) {
            // the map handed the items out in no fixed order
            items.sort();
            println!("    {price} cents: {}", items.join(", "));
        }
    }

    // Takeaway 6: nothing is lost
    assert_eq!(items_at.len(), 3);
    assert_eq!(items_at[&120], ["apples", "kiwis"]);
}

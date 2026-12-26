// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 13.14.2
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let till_one = ["apples", "pears", "apples", "plums"];
    let till_two = ["plums", "apples", "apples", "pears"];
    let sales: Arc<Mutex<HashMap<&str, u32>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let mut handles = Vec::new();
    for till in [till_one, till_two] {
        let sales = Arc::clone(&sales);
        handles.push(std::thread::spawn(move || {
            for item in till {
                *sales.lock().unwrap().entry(item).or_insert(0) += 1;
            }
        }));
    }
    // join first, print after, so the output is the same every run
    for handle in handles {
        handle.join().unwrap();
    }
    for item in ["apples", "pears", "plums"] {
        println!("    {item}: {}", sales.lock().unwrap()[item]);
    }

    // Takeaway 1: after the joins, main holds the only handle
    assert_eq!(Arc::strong_count(&sales), 1);
    // Takeaway 2: no update was lost
    let mut sold = 0;
    for count in sales.lock().unwrap().values() {
        sold += count;
    }
    assert_eq!(sold, 8);
    // Watch out: one Mutex for the whole map still loses nothing
    let busy: Mutex<HashMap<&str, u32>> = Mutex::new(HashMap::new());
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..1000 {
                    *busy.lock().unwrap().entry("apples").or_insert(0) += 1;
                }
            });
        }
    });
    assert_eq!(busy.lock().unwrap()["apples"], 8000);
    // Watch out: a panic while the lock is held poisons the Mutex
    std::panic::set_hook(Box::new(|_| {}));
    let _ = thread::scope(|scope| {
        scope
            .spawn(|| {
                let _guard = busy.lock().unwrap();
                panic!("till crashed");
            })
            .join()
    });
    let _ = std::panic::take_hook();
    assert!(busy.lock().is_err());

    scoped_threads();
}

// Code 13.14.4
fn scoped_threads() {
    let till_one = ["apples", "pears", "apples", "plums"];
    let till_two = ["plums", "apples", "apples", "pears"];
    let totals: Mutex<HashMap<&str, u32>> = Mutex::new(HashMap::new());
    // scope waits for every thread it started before it returns
    thread::scope(|scope| {
        for till in [till_one, till_two] {
            let totals = &totals;
            scope.spawn(move || {
                for item in till {
                    *totals.lock().unwrap().entry(item).or_insert(0) += 1;
                }
            });
        }
    });
    // no thread is left, so the map comes out of the Mutex
    let totals = totals.into_inner().unwrap();
    for item in ["apples", "pears", "plums"] {
        println!("    {item}: {}", totals[item]);
    }

    // Takeaway 4: the map is a plain HashMap again
    let plain: HashMap<&str, u32> = totals;
    assert_eq!(plain.len(), 3);
}

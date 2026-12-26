// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 18.6.2
fn main() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    let mut iterator = transactions.iter().peekable();
    while let Some(&(day, amount)) = iterator.next() {
        let mut net = amount;
        let mut count = 1;
        // look at the next transaction, take it only on the same day
        while let Some(&&(next_day, more)) = iterator.peek()
            && next_day == day
        {
            net += more;
            count += 1;
            iterator.next();
        }
        let noun = if count == 1 { "transaction" } else { "transactions" };
        println!("    day {day}: {count} {noun}, net {net}");
    }

    // Watch out: peek does not move on; asking twice gives the same item
    let mut look = transactions.iter().peekable();
    assert_eq!(look.peek(), Some(&&(1, 120)));
    assert_eq!(look.peek(), Some(&&(1, 120)));
    assert_eq!(look.next(), Some(&(1, 120)));
    assert_eq!(look.peek(), Some(&&(1, -45)));
    // Watch out: at the end, peek gives None, like next
    let mut last = transactions[5..].iter().peekable();
    last.next();
    assert_eq!(last.peek(), None);
    // Watch out: chunk_by on a slice makes the same four groups
    let groups: Vec<&[(u8, i32)]> =
        transactions.chunk_by(|left, right| left.0 == right.0).collect();
    assert_eq!(groups.len(), 4);
    assert_eq!(groups[2], [(4, 200), (4, -15)]);

    take_only_when_it_matches();
}

// Code 18.6.4
fn take_only_when_it_matches() {
    let transactions: [(u8, i32); 6] =
        [(1, 120), (1, -45), (2, -30), (4, 200), (4, -15), (5, -60)];

    let mut iterator = transactions.iter().peekable();
    while let Some(&(day, amount)) = iterator.next() {
        let mut net = amount;
        let mut count = 1;
        // next_if takes the next transaction only while it is on the same day
        while let Some(&(_, more)) = iterator.next_if(|next| next.0 == day) {
            net += more;
            count += 1;
        }
        let noun = if count == 1 { "transaction" } else { "transactions" };
        println!("    day {day}: {count} {noun}, net {net}");
    }

    // Takeaway 3: a failed next_if leaves the item in place
    let mut rest = transactions.iter().peekable();
    assert_eq!(rest.next_if(|next| next.0 == 2), None);
    assert_eq!(rest.next(), Some(&(1, 120)));
}

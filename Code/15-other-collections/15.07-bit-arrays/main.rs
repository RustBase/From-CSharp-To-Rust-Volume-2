// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 15.7.2
use fixedbitset::FixedBitSet;

fn main() {
    let grid: [[u8; 4]; 3] = [[5, 0, 2, 7], [1, 3, 0, 4], [6, 2, 8, 0]];
    // one bit per bay, numbered aisle * 4 + bay
    let mut morning = FixedBitSet::with_capacity(12);
    for aisle in 0..3 {
        for bay in 0..4 {
            if grid[aisle][bay] > 0 {
                morning.insert(aisle * 4 + bay);
            }
        }
    }
    // Display writes one digit per bit, bit 0 first
    println!("morning: {morning}");
    println!("occupied in the morning: {}", morning.count_ones(..));

    // Takeaway 1: with_capacity makes twelve clear bits
    let fresh = FixedBitSet::with_capacity(12);
    assert_eq!(fresh.len(), 12);
    assert_eq!(fresh.count_ones(..), 0);
    // Takeaway 1: set(bit, value) and contains, like Set and Get
    let mut copy = morning.clone();
    copy.set(6, true);
    assert!(copy.contains(6));
    assert!(!morning.contains(6));
    // Watch out: contains past the end is false, insert past the end panics
    assert!(!morning.contains(12));
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(|| {
        let mut bits = FixedBitSet::with_capacity(12);
        bits.insert(12);
    });
    let _ = std::panic::take_hook();
    assert!(caught.is_err());
    // Watch out: grow makes room
    let mut grown = morning.clone();
    grown.grow(16);
    grown.insert(12);
    assert_eq!(grown.len(), 16);
    // Watch out: a u16 holds twelve bits, printed highest bit first
    let mut morning_bits: u16 = 0;
    for aisle in 0..3 {
        for bay in 0..4 {
            if grid[aisle][bay] > 0 {
                morning_bits |= 1 << (aisle * 4 + bay);
            }
        }
    }
    assert_eq!(morning_bits.count_ones(), 9);
    assert_eq!(format!("{morning_bits:b}"), "11110111101");

    combine_two_shifts();
}

// Code 15.7.4
fn combine_two_shifts() {
    let mut morning = FixedBitSet::with_capacity(12);
    for bay in [0, 2, 3, 4, 5, 7, 8, 9, 10] {
        morning.insert(bay);
    }
    let mut evening = FixedBitSet::with_capacity(12);
    for bay in [1, 3, 9] {
        evening.insert(bay);
    }
    // the operators on two borrowed sets build a new set
    let both = &morning & &evening;
    let either = &morning | &evening;
    let mut occupied = Vec::new();
    for bay in both.ones() {
        occupied.push(bay.to_string());
    }
    let mut empty = Vec::new();
    for bay in either.zeroes() {
        empty.push(bay.to_string());
    }
    println!("occupied in both shifts: {}", occupied.join(", "));
    println!("empty all day: {}", empty.join(", "));

    // Takeaway 3: the operators leave both inputs alone
    assert_eq!(morning.count_ones(..), 9);
    assert_eq!(evening.count_ones(..), 3);
    // Takeaway 3: intersect_with changes the set it is called on
    let mut changed = morning.clone();
    changed.intersect_with(&evening);
    assert_eq!(changed, both);
    assert_eq!(format!("{changed}"), "000100000100");
    // Takeaway 3: ^ keeps the bays occupied in one shift only
    assert_eq!((&morning ^ &evening).count_ones(..), 8);
    let mut one_shift = morning.clone();
    one_shift.symmetric_difference_with(&evening);
    assert_eq!(one_shift.count_ones(..), 8);
    let mut any_shift = morning.clone();
    any_shift.union_with(&evening);
    assert_eq!(any_shift, either);
    // Watch out: union_with grows to the longer set
    let mut wider = morning.clone();
    wider.union_with(&FixedBitSet::with_capacity(16));
    assert_eq!(wider.len(), 16);
    let mut narrow = morning.clone();
    narrow.intersect_with(&FixedBitSet::with_capacity(16));
    assert_eq!(narrow.len(), 12);
}

// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 12.5.2
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Blocks(u32);

fn blocks_between(from: (i32, i32), to: (i32, i32)) -> Blocks {
    Blocks(from.0.abs_diff(to.0) + from.1.abs_diff(to.1))
}

fn delivery_fee(distance: Blocks, parcels: u32) -> u32 {
    distance.0 * 100 + parcels * 50
}

// Watch out: a type alias is only a second name for u32
type BlocksAlias = u32;

// Takeaway 4: the same pattern works in a parameter
fn fee_from_pattern(Blocks(blocks): Blocks, parcels: u32) -> u32 {
    blocks * 100 + parcels * 50
}

fn main() {
    let depot = (0, 0);
    let bakery = (3, 4);
    let library = (-2, 5);

    let first_leg = blocks_between(depot, bakery);
    let second_leg = blocks_between(bakery, library);
    println!("first leg: {} blocks", first_leg.0);
    println!("second leg: {} blocks", second_leg.0);
    let total = Blocks(first_leg.0 + second_leg.0);
    println!("route: {} blocks", total.0);
    println!("fee for 3 parcels: {} cents", delivery_fee(total, 3));

    // Takeaway 2: Blocks(..) builds, .0 reads
    assert_eq!(first_leg, Blocks(7));
    assert_eq!(total.0, 13);
    // Takeaway 4: a pattern in a parameter gives the same fee
    assert_eq!(fee_from_pattern(total, 3), 1450);
    // Takeaway 5: the wrapper costs no memory
    assert_eq!(std::mem::size_of::<Blocks>(), std::mem::size_of::<u32>());
    // Watch out: Debug prints the type name and the value
    assert_eq!(format!("{total:?}"), "Blocks(13)");
    // Watch out: Copy keeps total usable after the call
    assert_eq!(delivery_fee(total, 0), 1300);
    assert_eq!(total.0, 13);
    // Watch out: an alias mixes freely with u32
    let alias_distance: BlocksAlias = 13;
    let plain: u32 = alias_distance;
    assert_eq!(plain, total.0);

    compare_and_unpack();
}

// Code 12.5.4
fn compare_and_unpack() {
    let first_leg = Blocks(7);
    let second_leg = Blocks(6);
    let total = Blocks(13);

    // PartialOrd gives <, PartialEq gives ==
    let shorter = second_leg < first_leg;
    println!("second leg is shorter: {}", if shorter { "yes" } else { "no" });
    let seven = first_leg == Blocks(7);
    println!("first leg is 7 blocks: {}", if seven { "yes" } else { "no" });

    // a pattern takes the u32 back out
    let Blocks(route) = total;
    println!("route unpacked: {route} blocks");

    // Takeaway 3: the derived comparisons look at the field
    assert!(first_leg != second_leg);
    assert!(first_leg >= Blocks(7));
    assert_eq!(route, 13);
}

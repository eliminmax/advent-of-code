// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 01 Part 1
use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");
    let mut id_counts: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let n = line.parse().expect("valid input");
        id_counts.entry(n).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut ids: Vec<u32> = id_counts.keys().copied().collect();
    ids.sort_by_key(|v| Reverse(id_counts[v]));
    println!("{}", ids[0] * ids[1] * ids[2]);
}

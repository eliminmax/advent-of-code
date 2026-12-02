// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 02 Part 2

use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
#[repr(u8)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    const fn distance_to(self, next_color: Color) -> u32 {
        let distance = (((next_color as u32) + 6) - (self as u32)) % 6;
        if distance == 0 { 6 } else { distance }
    }
}

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");
    let mut counts: HashMap<_, u32> = HashMap::with_capacity(6);

    for b in input.trim().bytes() {
        counts
            .entry(match b {
                b'r' => Color::Red,
                b'o' => Color::Orange,
                b'y' => Color::Yellow,
                b'g' => Color::Green,
                b'b' => Color::Blue,
                b'v' => Color::Violet,
                c => panic!("Invalid instruction: {}", c.escape_ascii()),
            })
            .and_modify(|b| *b += 1)
            .or_insert(1);
    }

    let mut distance = 6 * counts.remove(&Color::Red).unwrap_or(0);
    let mut color = Color::Red;

    while !counts.is_empty() {
        let next_color = counts
            .keys()
            .copied()
            .max_by_key(|c| color.distance_to(*c))
            .unwrap();
        distance += color.distance_to(next_color) + (6 * (counts[&next_color] - 1));
        counts.remove(&next_color);
        color = next_color;
    }

    println!("{distance}");
}

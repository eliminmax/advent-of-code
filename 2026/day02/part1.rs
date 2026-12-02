// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 02 Part 1

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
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

    let (distance, _end_color) = input
        .trim()
        .bytes()
        .map(|b| match b {
            b'r' => Color::Red,
            b'o' => Color::Orange,
            b'y' => Color::Yellow,
            b'g' => Color::Green,
            b'b' => Color::Blue,
            b'v' => Color::Violet,
            c => panic!("Invalid instruction: {}", c.escape_ascii()),
        })
        .fold((0_u32, Color::Red), |(d, c), nc| {
            (d + c.distance_to(nc), nc)
        });
    println!("{distance}");
}

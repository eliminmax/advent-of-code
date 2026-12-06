// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 05 Part 2

use std::collections::HashSet;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Button {
    Digit(u8),
    Mul(u8),
    Div(u8),
    Subst { from: u8, to: u8 },
    Oct,
    Bksp,
}

impl Button {
    fn apply_to(self, time: u32) -> u32 {
        let new_time = match self {
            Button::Digit(d) => time * 10 + u32::from(d),
            Button::Mul(d) => time * u32::from(d),
            Button::Div(d) => time / u32::from(d),
            Button::Subst { from, to } => {
                let repr = time.to_string();
                let from = char::from(from + b'0');
                let to = char::from(to + b'0').to_string();
                repr.replace(from, &to).parse().unwrap()
            }
            Button::Oct => format!("{time:o}").parse().unwrap(),
            Button::Bksp => time / 10,
        };
        if new_time <= 9999 { new_time } else { time }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.as_bytes() {
            [b'[', d @ b'0'..=b'9', b']'] => Ok(Self::Digit(d - b'0')),
            [b'[', b'*', d @ b'0'..=b'9', b']'] => Ok(Self::Mul(d - b'0')),
            [b'[', b'/', d @ b'0'..=b'9', b']'] => Ok(Self::Div(d - b'0')),
            [b'[', from @ b'0'..=b'9', b'-', b'>', to @ b'0'..=b'9', b']'] => Ok(Self::Subst {
                from: from - b'0',
                to: to - b'0',
            }),
            b"[oct]" => Ok(Self::Oct),
            b"[bksp]" => Ok(Self::Bksp),
            _ => Err(s.to_owned()),
        }
    }
}

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");
    let buttons = input
        .split_ascii_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<Button>, _>>()
        .unwrap();

    let mut values = HashSet::from([0]);
    let mut stack = vec![0];
    while let Some(time) = stack.pop() {
        for button in buttons.iter().copied() {
            let new_time = button.apply_to(time);
            if values.insert(new_time) {
                stack.push(new_time);
            }
        }
    }

    println!("{}", values.into_iter().sum::<u32>());
}

// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 08 Part 1

use std::str::FromStr;

#[derive(Debug)]
struct PWGen {
    seed: String,
    start: usize,
    len: usize,
}

impl PWGen {
    fn password(self) -> String {
        let PWGen { seed, start, len } = self;
        let mut pw_bytes = seed.into_bytes();

        for round in 1.. {
            let begin_new = pw_bytes.len();
            pw_bytes.extend_from_within(round - 1..round * 2 - 1);
            pw_bytes[begin_new..].reverse();

            if pw_bytes.len() > start + len {
                return str::from_utf8(&pw_bytes[start - 1..start - 1 + len])
                    .expect("ASCII")
                    .to_owned();
            }
        }
        panic!("overflow in round counter")
    }
}

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");

    let pw_gen: PWGen = input.parse().unwrap();
    println!("{}", pw_gen.password());
}

#[derive(Debug)]
enum ParseError {
    ParseIntError(#[allow(dead_code, reason = "for Debug impl")] std::num::ParseIntError),
    BadFormat,
    ExtraData,
}

impl FromStr for PWGen {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let mut line_val = |prefix: &str| {
            lines
                .next()
                .and_then(|l| l.strip_prefix(prefix))
                .ok_or(ParseError::BadFormat)
        };
        let seed = line_val("Seed: ")?.to_owned();

        let start = line_val("Password start: ")?.parse()?;

        let len = line_val("Password length: ")?.parse()?;

        if lines.next().is_some() {
            Err(ParseError::ExtraData)
        } else {
            Ok(PWGen { seed, start, len })
        }
    }
}

impl From<std::num::ParseIntError> for ParseError {
    fn from(e: std::num::ParseIntError) -> Self {
        Self::ParseIntError(e)
    }
}

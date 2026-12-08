// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 08 Part 2

use std::str::FromStr;

#[derive(Debug)]
struct PWGen {
    seed: String,
    start: usize,
    len: usize,
}

impl PWGen {
    fn resolve_index(&self, index: usize) -> usize {
        assert_ne!(index, 0);
        if index <= self.seed.len() {
            return index;
        }
        let mut size = self.seed.len();
        for round in 1.. {
            let span_start = size + 1;
            let span_end = size + round;
            if (span_start..=span_end).contains(&index) {
                let offset = span_end - index;
                return self.resolve_index(round + offset);
            }
            size = span_end;
        }
        panic!("overflow in round count");
    }

    fn password(&self) -> String {
        let mut pw = String::new();

        for i in (self.start)..(self.start + self.len) {
            pw.push(char::from(self.seed.as_bytes()[self.resolve_index(i) - 1]));
        }
        pw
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
    NonASCIISeed(#[allow(dead_code, reason = "for Debug impl")] String),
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
        if !seed.is_ascii() {
            return Err(ParseError::NonASCIISeed(seed));
        }

        let start = line_val("Password start: ")?.parse::<usize>()? + 100000000000000;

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

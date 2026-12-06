// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 04 Part 1

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
enum Color {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
}

impl Color {
    const ALL: [Color; 6] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];
}

#[derive(Debug, PartialEq)]
struct Barcode(Vec<Option<Color>>);

impl Barcode {
    /// Parse a line of input into a [`Barcode`], panicking if it contains characters other than
    /// `r`, `o`, `y`, `g`, `b`, `v`, `?` once whitespace is [`trim`]med.
    ///
    /// [`trim`]: str::trim
    fn from_input_line(line: &str) -> Self {
        Self(
            line.trim()
                .bytes()
                .map(|b| match b {
                    b'r' => Some(Color::Red),
                    b'o' => Some(Color::Orange),
                    b'y' => Some(Color::Yellow),
                    b'g' => Some(Color::Green),
                    b'b' => Some(Color::Blue),
                    b'v' => Some(Color::Violet),
                    b'?' => None,
                    c => panic!("Input contains unexpected byte {}", c.escape_ascii()),
                })
                .collect(),
        )
    }

    fn min_solution(&self) -> Sequence {
        use std::collections::VecDeque;
        let mut queue = VecDeque::new();
        let start = self.starting_sequence();
        if start.test(self) == TestOutcome::Matched {
            return start;
        }
        queue.push_back(start);

        while let Some(seq) = queue.pop_front() {
            for next_seq in seq.continuation() {
                match next_seq.test(self) {
                    TestOutcome::Matched => return next_seq,
                    TestOutcome::NotYetMatched => queue.push_back(next_seq),
                    TestOutcome::Impossible => (),
                }
            }
        }
        unreachable!()
    }

    fn starting_sequence(&self) -> Sequence {
        let start: Vec<_> = self
            .0
            .iter()
            .copied()
            .take_while(|t| t.is_some())
            .flatten()
            .collect();
        if start.is_empty() {
            Sequence(start)
        } else {
            for subrange in (1..=(start.len())).map(|c| std::range::Range::from(0..c)) {
                if start[subrange]
                    .iter()
                    .cycle()
                    .copied()
                    .take(start.len())
                    .zip(&start)
                    .all(|(a, &b)| a == b)
                {
                    return Sequence(start[subrange].to_owned());
                }
            }
            Sequence(start)
        }
    }
}

#[derive(Default, Debug, PartialEq, Clone)]
struct Sequence(Vec<Color>);

#[derive(Debug, PartialEq, Eq, Clone)]
enum TestOutcome {
    Matched,
    NotYetMatched,
    Impossible,
}

impl Sequence {
    fn test(&self, barcode: &Barcode) -> TestOutcome {
        if self.0.is_empty() {
            return TestOutcome::NotYetMatched;
        }
        debug_assert!(self.0.len() <= barcode.0.len());

        if !self
            .0
            .iter()
            .copied()
            .zip(barcode.0.iter())
            .all(|(instr, bar)| bar.is_none_or(|b| instr == b))
        {
            return TestOutcome::Impossible;
        }

        let mut cycle = self.0.iter().cycle();
        for bar in barcode.0.iter().skip(self.len()).copied() {
            let color = *cycle.next().unwrap();
            if let Some(bar) = bar
                && bar != color
            {
                return TestOutcome::NotYetMatched;
            }
        }

        TestOutcome::Matched
    }

    fn continuation(&self) -> impl Iterator<Item = Self> {
        Color::ALL.into_iter().map(|i| {
            let mut n = self.0.clone();
            n.push(i);
            Sequence(n)
        })
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");

    println!(
        "{}",
        input
            .lines()
            .map(|l| Barcode::from_input_line(l).min_solution().len())
            .sum::<usize>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! color {
        (r) => {
            Color::Red
        };
        (o) => {
            Color::Orange
        };
        (y) => {
            Color::Yellow
        };
        (g) => {
            Color::Green
        };
        (b) => {
            Color::Blue
        };
        (v) => {
            Color::Violet
        };
    }
    macro_rules! seq {
        [$($tok:tt )+] => { Sequence(vec![$(color!($tok)),+]) };
    }

    #[test]
    fn five_wildcards() {
        let barcode = Barcode::from_input_line("?????");
        assert_eq!(barcode, Barcode(vec![None; 5]));
        for color in Color::ALL {
            assert_eq!(Sequence(vec![color]).test(&barcode), TestOutcome::Matched);
        }
        assert_eq!(barcode.starting_sequence().len(), 0);
        assert_eq!(barcode.min_solution().len(), 1);
    }

    #[test]
    fn rgb_repeated() {
        let barcode = Barcode::from_input_line(&"rgb".repeat(5));
        let min_start = barcode.starting_sequence();
        assert_eq!(min_start, seq![r g b]);
        assert_eq!(min_start.test(&barcode), TestOutcome::Matched);
    }

    #[test]
    fn mixed() {
        let barcode = Barcode::from_input_line("y??oy");
        let solution = barcode.min_solution();
        assert_eq!(solution, seq![y o]);
    }

    #[test]
    fn mid_cycle_cut() {
        let barcode = Barcode::from_input_line("roygbvroygbvroyg");
        assert_eq!(barcode.starting_sequence(), seq![r o y g b v])
    }
}

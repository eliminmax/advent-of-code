// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 04 Part 2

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

    fn min_solution(&self) -> usize {
        'outer: for size in 1..self.0.len() {
            let mut chunks = self.0.chunks(size);
            let mut seq = chunks.next().expect("chunk smaller than len").to_vec();
            for chunk in chunks {
                for (i, c) in chunk.iter().copied().enumerate() {
                    match (seq[i], c) {
                        (_, None) => (),
                        (Some(a), Some(b)) => {
                            if a != b {
                                continue 'outer;
                            }
                        }
                        (None, c @ Some(_)) => seq[i] = c,
                    }
                }
            }

            return size;
        }

        unreachable!()
    }
}

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");
    let barcode: String = input.lines().collect();
    let barcode = Barcode::from_input_line(&barcode);

    println!("{}", barcode.min_solution());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_wildcards() {
        let barcode = Barcode::from_input_line("?????");
        assert_eq!(barcode, Barcode(vec![None; 5]));
        assert_eq!(barcode.min_solution(), 1);
    }

    #[test]
    fn rgb_repeated() {
        let barcode = Barcode::from_input_line(&"rgb".repeat(5));
        assert_eq!(barcode.min_solution(), 3);
    }

    #[test]
    fn mixed() {
        let barcode = Barcode::from_input_line("y??oy");
        let solution = barcode.min_solution();
        assert_eq!(solution, 2);
    }

    #[test]
    fn mid_cycle_cut() {
        let barcode = Barcode::from_input_line("roygbvroygbvroyg");
        assert_eq!(barcode.min_solution(), 6);
    }
}

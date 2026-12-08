// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 07 Part 1

use std::collections::HashMap;
use std::fmt::{self, Display};
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Instruction<'input> {
    At { x: i32, y: i32 },
    OffsetFrom { id: &'input str, x: i32, y: i32 },
    Between(&'input str, &'input str),
}

impl<'input> Instruction<'input> {
    fn parse(line: &'input str) -> Result<(&'input str, Self), InstrParseError<'input>> {
        let parse_coords = |coord_string: &str| -> Result<(i32, i32), InstrParseError<'input>> {
            let (x, y) = coord_string
                .split_once(',')
                .ok_or(InstrParseError::BadStructure(line))?;
            Ok((x.parse()?, y.parse()?))
        };

        let parts: Vec<&'input str> = line.split_ascii_whitespace().collect();

        match &parts[..] {
            [id, "is", "at", coords] => {
                let (x, y) = parse_coords(coords)?;
                Ok((id, (Instruction::At { x, y })))
            }
            [id0, "is", offset, "from", id1] => {
                let (x, y) = parse_coords(offset)?;
                Ok((id0, (Instruction::OffsetFrom { id: id1, x, y })))
            }
            [id0, "is", "between", id1, "and", id2] => Ok((id0, (Instruction::Between(id1, id2)))),
            _ => Err(InstrParseError::BadStructure(line)),
        }
    }

    fn resolve(
        id: &'input str,
        instrs: &mut HashMap<&'input str, Instruction<'input>>,
    ) -> (i32, i32) {
        // work around ownership issues by calculating and updating separately
        fn resolve_inner<'i>(
            instr: Instruction<'i>,
            instrs: &mut HashMap<&'i str, Instruction<'i>>,
        ) -> (i32, i32) {
            match instr {
                Instruction::At { x, y } => (x, y),
                Instruction::OffsetFrom { id, x, y } => {
                    let (x0, y0) = Instruction::resolve(id, instrs);
                    (x + x0, y + y0)
                }
                Instruction::Between(a, b) => {
                    let (x0, y0) = Instruction::resolve(a, instrs);
                    let (x1, y1) = Instruction::resolve(b, instrs);
                    (x0.midpoint(x1), y0.midpoint(y1))
                }
            }
        }

        let instr = instrs[id];
        let (x, y) = resolve_inner(instr, instrs);
        instrs.insert(id, Self::At { x, y });
        (x, y)
    }
}

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");

    let mut instrs =
        HashMap::from_iter(input.lines().map(|line| Instruction::parse(line).unwrap()));

    let (x, y) = Instruction::resolve("SHOVEL", &mut instrs);
    println!("{x},{y}");
}

#[derive(Debug)]
enum InstrParseError<'input> {
    BadStructure(&'input str),
    ParseInt(ParseIntError),
}

impl From<ParseIntError> for InstrParseError<'static> {
    fn from(value: ParseIntError) -> Self {
        Self::ParseInt(value)
    }
}

impl Display for InstrParseError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InstrParseError::BadStructure(s) => {
                write!(f, "Bad instruction format: {s:?}")
            }
            InstrParseError::ParseInt(err) => {
                write!(f, "Failed to parse instruction: {err}")
            }
        }
    }
}

impl std::error::Error for InstrParseError<'_> {}

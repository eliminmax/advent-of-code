#!/usr/bin/env python3

# SPDX-FileCopyrightText: 2026 Eli Array Minkoff
#
# SPDX-License-Identifier: 0BSD

# Solution to AoC 2026 Day 03 Part 1

from collections.abc import Iterable
from sys import argv


def main(input_lines: Iterable[str]) -> int:
    count = 0
    lines = list(input_lines)
    # Count top-left corners of squares, skipping last row and column as they
    # can't have a top-left corner within them
    for row, line in enumerate(lines[:-1]):
        for col, char in enumerate(line[:-1]):
            if char == "#":
                for dist, c in enumerate(line[col + 1:], 1):
                    if c == "#":
                        try:
                            if lines[row + dist][col] == "#":
                                if lines[row + dist][col + dist] == "#":
                                    count += 1
                        except IndexError:
                            pass

    return count


if __name__ == "__main__":
    with open(argv[1] if argv[1:] else "input", "r") as f:
        print(main(f))

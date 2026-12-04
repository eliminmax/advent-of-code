#!/usr/bin/env python3

# SPDX-FileCopyrightText: 2026 Eli Array Minkoff
#
# SPDX-License-Identifier: 0BSD

# Solution to AoC 2026 Day 03 Part 2

from typing import TypeAlias
from collections.abc import Iterable
from collections import deque
from sys import argv

Point: TypeAlias = tuple[int, int]
Square: TypeAlias = tuple[Point, Point, Point, Point]


def main(input_lines: Iterable[str]) -> int:
    queue: deque[Point] = deque()
    points: set[Point] = set()
    lines = list(input_lines)
    # Count top-left corners of squares, skipping last row and column as they
    # can't have a top-left corner within them
    for row, line in enumerate(lines):
        for col, char in enumerate(line):
            if char == "#":
                queue.append((row, col))
                points.add((row, col))

    count = 0
    while queue:
        r0, c0 = queue.popleft()
        # For each point left in the queue that's to the right of the start,
        # and is not in a higher row, compute the difference in row and column,
        # and compute the positions of the other 2 corners from that.
        # Increment the counter if both are present.
        for r1, c1 in queue:
            dr = r1 - r0
            dc = c1 - c0
            if dr >= 0 and dc > 0:
                r2, c2 = (r1 + dc, c1 - dr)
                r3, c3 = (r2 - dr, c2 - dc)
                if (r2, c2) in points and (r3, c3) in points:
                    count += 1

    return count


if __name__ == "__main__":
    with open(argv[1] if argv[1:] else "input", "r") as f:
        print(main(f))

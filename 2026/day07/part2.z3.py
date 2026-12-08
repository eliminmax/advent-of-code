#!/usr/bin/env python3

# SPDX-FileCopyrightText: 2026 Eli Array Minkoff
#
# SPDX-License-Identifier: 0BSD

# Solution to AoC 2026 Day 07 Part 2

import sys
import z3  # type: ignore[import-untyped]
from z3 import Real

from typing import NamedTuple, TypeAlias


class IsAt(NamedTuple):
    id: Real
    x: int
    y: int

    def add_x(self, solver: z3.Solver):
        solver.add(self.id == self.x)

    def add_y(self, solver: z3.Solver):
        solver.add(self.id == self.y)


class IsOffsetFrom(NamedTuple):
    id: Real
    from_id: Real
    dx: int
    dy: int

    def add_x(self, solver: z3.Solver):
        solver.add(self.id == self.from_id + self.dx)

    def add_y(self, solver: z3.Solver):
        solver.add(self.id == self.from_id + self.dy)


class IsBetween(NamedTuple):
    id: Real
    a: Real
    b: Real

    def add_x(self, solver: z3.Solver):
        solver.add(self.id == (self.a + self.b) / 2)

    def add_y(self, solver: z3.Solver):
        solver.add(self.id == (self.a + self.b) / 2)


Instruction: TypeAlias = IsAt | IsOffsetFrom | IsBetween


def parse_line(line: str) -> Instruction:
    match line.split():
        case [id, "is", "at", coords]:
            x, y = coords.split(",")
            return IsAt(Real(id), int(x), int(y))
        case [id, "is", offset, "from", from_id]:
            dx, dy = offset.split(",")
            return IsOffsetFrom(Real(id), Real(from_id), int(dx), int(dy))
        case [id, "is", "between", a, "and", b]:
            return IsBetween(Real(id), Real(a), Real(b))
        case _:
            raise ValueError


def solve_for(id: str, instrs: list[Instruction]) -> tuple[int, int]:
    x_solver = z3.Solver()
    y_solver = z3.Solver()

    for instr in instrs:
        instr.add_x(x_solver)
        instr.add_y(y_solver)

    x_solver.check()
    x = x_solver.model().evaluate(Real(id)).as_long()
    y_solver.check()
    y = y_solver.model().evaluate(Real(id)).as_long()
    return x, y


def main() -> None:
    with open(sys.argv[1] if sys.argv[1:] else "input", "r") as f:
        instructions = [parse_line(line) for line in f]
    x, y = solve_for("X", instructions)
    print(f"{x},{y}")


if __name__ == "__main__":
    main()

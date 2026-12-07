// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 06 Part 2

use std::collections::HashMap;

// I looked at the actual input to inform my approach, and found the following:
//
// There are 1681 unique IDs. They are non-contiguous, and all fit within the range `1..=2026`.
// There are 4 IDs that have 2 links, 156 that have 3 links, and 1521 that have 4 links.
//
// The numbers are all consistent with a 41x41 grid with no missing links.

type Grid<const N: usize> = [[u16; N]; N];

fn build_grid<const N: usize>(mut links: HashMap<u16, Vec<u16>>) -> Box<Grid<N>> {
    let mut grid: Box<Grid<N>> = Box::new([[0; N]; N]);
    let start = links
        .iter()
        .find(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .unwrap();
    grid[0][0] = start;

    // fill out top
    for col in 1..N {
        let prev = grid[0][col - 1];
        let mut candidates = links[&prev].clone();
        candidates.retain(|cand| links[cand].len() < 4);
        match &candidates[..] {
            [id, ..] => {
                links.get_mut(&prev).unwrap().retain(|n| *n != *id);
                links.get_mut(id).unwrap().retain(|n| *n != prev);
                grid[0][col] = *id;
            }
            [] => panic!("No candidates available"),
        }
    }

    // fill out left side
    for row in 1..N {
        let prev = grid[row - 1][0];
        let mut candidates = links[&prev].clone();
        candidates.retain(|cand| links[cand].len() < 4);
        match &candidates[..] {
            [id, ..] => {
                links.get_mut(&prev).unwrap().retain(|n| *n != *id);
                links.get_mut(id).unwrap().retain(|n| *n != prev);
                grid[row][0] = *id;
            }
            [] => panic!("No candidates available"),
        }
    }

    // fill out the rest
    for row in 1..=(N - 2 + 1) {
        for col in 1..=(N - 2 + 1) {
            let top_neighbor = grid[row - 1][col];
            let left_neighbor = grid[row][col - 1];
            let mut candidates = links[&top_neighbor].clone();
            let candidates_from_left = links[&left_neighbor].clone();
            candidates.retain(|cand| candidates_from_left.contains(cand));
            match &candidates[..] {
                [id] => {
                    links.get_mut(&top_neighbor).unwrap().retain(|n| *n != *id);
                    links.get_mut(&left_neighbor).unwrap().retain(|n| *n != *id);
                    links
                        .get_mut(id)
                        .unwrap()
                        .retain(|n| *n != left_neighbor && *n != top_neighbor);
                    grid[row][col] = *id;
                }
                n => panic!("Expected 1 candidate, but got {}: {n:?}.", n.len()),
            }
        }
    }

    grid
}

fn coords_of<const N: usize>(grid: &Grid<N>, target_id: u16) -> (usize, usize) {
    for (y, row) in grid.iter().copied().enumerate() {
        for (x, id) in row.iter().copied().enumerate() {
            if target_id == id {
                return (x, y);
            }
        }
    }
    panic!("{target_id} not found in grid")
}

const fn const_min3(a: usize, b: usize, c: usize) -> usize {
    let ab_min = if a <= b { a } else { b };
    if ab_min <= c { ab_min } else { c }
}

const TARGET_COORDS: [(usize, usize); 3] = [(47, 30), (29, 59), (56, 35)];
const X_SHIFT: usize = const_min3(TARGET_COORDS[0].0, TARGET_COORDS[1].0, TARGET_COORDS[2].0);
const Y_SHIFT: usize = const_min3(TARGET_COORDS[0].1, TARGET_COORDS[1].1, TARGET_COORDS[2].1);
const TARGET_OFFSETS: [(usize, usize); 3] = [
    {
        let (x, y) = TARGET_COORDS[0];
        (x - X_SHIFT, y - Y_SHIFT)
    },
    {
        let (x, y) = TARGET_COORDS[1];
        (x - X_SHIFT, y - Y_SHIFT)
    },
    {
        let (x, y) = TARGET_COORDS[2];
        (x - X_SHIFT, y - Y_SHIFT)
    },
];

/// swap the x and y axis of the grid
fn transpose_grid<const N: usize>(grid: &mut Grid<N>) {
    let original = Box::new(*grid);

    for y in 0..N {
        for x in 0..N {
            grid[y][x] = original[x][y];
        }
    }
}

fn rotate_grid<const N: usize>(grid: &mut Grid<N>) {
    transpose_grid(grid);
    flip_grid(grid);
}

fn flip_grid<const N: usize>(grid: &mut Grid<N>) {
    grid.iter_mut().for_each(|row| row.reverse());
}

fn check_orientation<const N: usize>(grid: &Grid<N>) -> bool {
    let (x1, y1) = coords_of(grid, 1);
    let (x2, y2) = coords_of(grid, 2);
    let (x3, y3) = coords_of(grid, 3);

    let xmin = x1.min(x2).min(x3);
    let ymin = y1.min(y2).min(y3);

    let offsets = [
        (x1 - xmin, y1 - ymin),
        (x2 - xmin, y2 - ymin),
        (x3 - xmin, y3 - ymin),
    ];

    offsets == TARGET_OFFSETS
}

fn solve_grid<const N: usize>(mut grid: Box<Grid<N>>) -> (usize, usize) {
    let mut options = Vec::new();
    options.push(*grid);
    rotate_grid(&mut grid);
    options.push(*grid);
    rotate_grid(&mut grid);
    options.push(*grid);
    rotate_grid(&mut grid);
    options.push(*grid);
    transpose_grid(&mut grid);
    options.push(*grid);
    rotate_grid(&mut grid);
    options.push(*grid);
    rotate_grid(&mut grid);
    options.push(*grid);
    rotate_grid(&mut grid);
    options.push(*grid);

    let grid = options.iter().find(|c| check_orientation(c)).unwrap();

    let (x1, y1) = coords_of(grid, 1);
    let (x2, y2) = coords_of(grid, 2);
    let (x3, y3) = coords_of(grid, 3);

    let xmin = x1.min(x2).min(x3);
    let ymin = y1.min(y2).min(y3);
    let (x, y) = coords_of(grid, 2026);
    (x + X_SHIFT - xmin, y + Y_SHIFT - ymin)
}

fn main() {
    use std::env::args;
    use std::fs::read_to_string;
    let input =
        read_to_string(args().nth(1).as_deref().unwrap_or("input")).expect("Failed to read file!");

    // I found the next power of 2 after the maximum id number in my input and doubled it to get a
    // reasonable capacity for all_links.
    let mut all_links: HashMap<u16, Vec<u16>> = HashMap::with_capacity(4096);

    for line in input.lines() {
        // parse
        let (id, links_with) = line.split_once('-').unwrap();
        let id = id.parse().unwrap();
        let links_with: Vec<u16> = links_with
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .unwrap();

        // register links to id
        all_links
            .entry(id)
            .and_modify(|id_links| {
                links_with
                    .iter()
                    .copied()
                    .for_each(|link_id| id_links.push(link_id))
            })
            .or_insert(links_with.clone());

        for linked_id in links_with {
            all_links
                .entry(linked_id)
                .and_modify(|links| links.push(id))
                .or_insert(vec![id]);
        }
    }
    let grid = build_grid::<41>(all_links);
    let (x, y) = solve_grid(grid);
    println!("{x},{y}");
}

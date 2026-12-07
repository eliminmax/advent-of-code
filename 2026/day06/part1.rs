// SPDX-FileCopyrightText: 2026 Eli Array Minkoff
//
// SPDX-License-Identifier: 0BSD

// Solution to AoC 2026 Day 06 Part 1

use std::collections::HashMap;

// I looked at the actual input to inform my approach, and found the following:
//
// There are 1681 unique IDs. They are non-contiguous, and all fit within the range `1..=2026`.
// There are 4 IDs that have 2 links, 156 that have 3 links, and 1521 that have 4 links.
//
// The numbers are all consistent with a 41x41 grid with no missing links.

fn find_middle<const N: usize>(mut links: HashMap<u16, Vec<u16>>) -> u16 {
    let mut grid: Box<[[u16; N]; N]> = Box::new([[0; N]; N]);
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

    grid[N / 2][N / 2]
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
    println!("{}", find_middle::<41>(all_links));
}

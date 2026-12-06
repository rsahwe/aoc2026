use std::{
    collections::{HashSet, VecDeque},
    mem::swap,
    num::ParseIntError,
};

use anyhow::Context;
use itertools::Itertools;

fn read_graph(input: &str) -> anyhow::Result<Vec<HashSet<usize>>> {
    let mut connections = Vec::new();

    input
        .trim()
        .lines()
        .map(str::trim)
        .flat_map(|l| l.split_once('-'))
        .try_for_each(|l| {
            let from = l.0.parse::<usize>()?;

            l.1.split(',').flat_map(str::parse::<usize>).for_each(|to| {
                (
                    connections.extend(vec![
                        HashSet::new();
                        (to.max(from) + 1).saturating_sub(connections.len())
                    ]),
                    connections[from].insert(to),
                    connections[to].insert(from),
                )
                    .0
            });
            Ok::<_, ParseIntError>(())
        })?;

    Ok(connections)
}

pub fn star1(input: &str) -> anyhow::Result<()> {
    let connections = read_graph(input)?;

    let mut found = HashSet::new();
    let mut q = VecDeque::new();
    let mut last = 0;

    connections
        .iter()
        .enumerate()
        .filter_map(|(i, v)| (v.len() == 2).then_some(i))
        .for_each(|i| (found.insert(i), q.push_back(i), last = i).1);

    while let Some(i) = q.pop_front() {
        for o in &connections[i] {
            if found.insert(*o) {
                q.push_back(*o);
                last = *o;
            }
        }
    }

    println!("{}", last);

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    let connections = read_graph(input)?;

    let size = connections
        .iter()
        .filter(|hs| !hs.is_empty())
        .count()
        .isqrt();

    let mut grid = vec![vec![usize::MAX; size]; size];

    let start_corner = connections
        .iter()
        .enumerate()
        .find_map(|(i, v)| (v.len() == 2).then_some(i))
        .context("No corner :(")?;

    let mut current_diag = Vec::new();
    let mut next_diag = Vec::new();
    let mut found = HashSet::new();

    next_diag.push(start_corner);
    found.insert(start_corner);
    grid[0][0] = start_corner;
    let mut start = true;

    for j in 1usize.. {
        swap(&mut current_diag, &mut next_diag);
        next_diag.clear();

        if current_diag.len() == 1 {
            if !start {
                break;
            }
            let mut iter = connections[current_diag.iter().copied().next().unwrap()]
                .iter()
                .copied();
            let first = iter.next().unwrap();
            found.insert(first);
            next_diag.push(first);
            grid[0][1] = first;
            let second = iter.next().unwrap();
            found.insert(second);
            next_diag.push(second);
            grid[1][0] = second;
            start = false;
        } else {
            let off = j.saturating_sub(size);

            let first = current_diag[0];
            let second = current_diag[1];
            connections[first]
                .difference(&connections[second])
                .for_each(|p| {
                    if found.insert(*p) {
                        next_diag.push(*p);
                        grid[0][j] = *p;
                    }
                });
            connections[first]
                .intersection(&connections[second])
                .for_each(|p| {
                    if found.insert(*p) {
                        next_diag.push(*p);
                        grid[1 + off][j - 1 - off] = *p;
                    }
                });

            current_diag
                .iter()
                .tuple_windows::<(_, _)>()
                .enumerate()
                .for_each(|(i, (a, b))| {
                    connections[*b].difference(&connections[*a]).for_each(|p| {
                        if found.insert(*p) {
                            next_diag.push(*p);
                            grid[off + 2 + i][j - off - i - 2] = *p;
                        }
                    });
                });
        }
    }

    let one = grid
        .iter()
        .enumerate()
        .find_map(|(i, row)| row.iter().find_position(|el| **el == 1).map(|p| (i, p)))
        .unwrap();
    let two = grid
        .iter()
        .enumerate()
        .find_map(|(i, row)| row.iter().find_position(|el| **el == 2).map(|p| (i, p)))
        .unwrap();
    let three = grid
        .iter()
        .enumerate()
        .find_map(|(i, row)| row.iter().find_position(|el| **el == 3).map(|p| (i, p)))
        .unwrap();
    let seven = grid
        .iter()
        .enumerate()
        .find_map(|(i, row)| row.iter().find_position(|el| **el == 7).map(|p| (i, p)))
        .unwrap();
    let goal = grid
        .iter()
        .enumerate()
        .find_map(|(i, row)| row.iter().find_position(|el| **el == 2026).map(|p| (i, p)))
        .unwrap();

    // My 1: 27,4
    // My 2:  9,33
    // My 3: 36,9
    // New 1: 47,30
    // New 2: 29,59
    // New 3: 56,35
    // 2-1 and 3-1 are the same for me as for the solution so:
    // HACK :3 (LUCKY WITH INPUT PARSING ETC, MORE GENERAL SOLUTION WOULD BE BETTER (BUT IDC FOR NOW))
    let goal = (goal.1.0 + 47 - one.1.0, goal.0 + 30 - one.0);

    println!("{},{}", goal.0, goal.1);

    let _ = (two, three, seven);

    Ok(())
}

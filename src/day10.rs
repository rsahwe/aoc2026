#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Field {
    Robot,
    Path,
    Crystal,
    Safespot,
}

use std::collections::{HashSet, VecDeque};

use Field::*;
use itertools::Itertools;
use rayon::iter::{ParallelBridge, ParallelIterator};

fn read_board(input: &str) -> Vec<Vec<Field>> {
    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().map(|c| match c {
            b'@' => Robot,
            b'.' => Path,
            b'#' => Crystal,
            b'S' => Safespot,
            _ => unreachable!(),
        }).collect_vec()).collect_vec()
}

pub fn star1(input: &str) -> anyhow::Result<()> {
    println!("{}", input.trim().split("\n\n").map(|input| {
        let board = read_board(input);

        board.iter().enumerate().map(|(y, row)| row.iter().enumerate().filter_map(|(x, el)| {
            if *el != Robot { None? };
            let mut visited = HashSet::new();
            visited.insert((x, y));
            let mut queue = VecDeque::new();
            queue.push_back((0, (x, y)));

            Some('outer: loop {
                let Some((d, (x, y))) = queue.pop_front() else { unreachable!() };

                for o in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (x, y) = (x.checked_add_signed(o.0).unwrap(), y.checked_add_signed(o.1).unwrap());

                    match board[y][x] {
                        Safespot => break 'outer d + 1,
                        Path => if visited.insert((x, y)) {
                            queue.push_back((d + 1, (x, y)));
                        },
                        _ => continue,
                    }
                }
            })
        }).sum::<usize>()).sum::<usize>()
    }).product::<usize>());

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    println!("{}", input.trim().split("\n\n").par_bridge().map(|input| {
        let board = read_board(input);

        let robots = board.iter().enumerate().flat_map(|(y, row)| row.iter().enumerate().filter_map(move |(x, el)| (*el == Robot).then_some((x as u8, y as u8)))).collect_vec();

        let mut visited = HashSet::new();
        visited.insert(robots.clone());
        let mut queue = VecDeque::new();
        queue.push_back((0, robots));

        'outer: loop {
            let Some((d, robots)) = queue.pop_front() else { unreachable!() };

            for o in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let mut finish_count = 0;

                let new_robots = robots.iter().map(|(x, y)| {
                    let nx = x.checked_add_signed(o.0).unwrap();
                    let ny = y.checked_add_signed(o.1).unwrap();

                    match board[ny as usize][nx as usize] {
                        Path | Robot => (nx, ny),
                        Safespot => (finish_count += 1, (nx, ny)).1,
                        Crystal if board[*y as usize][*x as usize] == Safespot => (finish_count += 1, (*x, *y)).1,
                        Crystal => (*x, *y),
                    }
                }).collect_vec();

                if finish_count == new_robots.len() {
                    break 'outer d + 1;
                }

                if visited.insert(new_robots.clone()) {
                    queue.push_back((d + 1, new_robots));
                }
            }
        }
    }).product::<usize>());

    Ok(())
}

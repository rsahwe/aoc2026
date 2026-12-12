use std::{
    cmp::Reverse,
    collections::{BTreeSet, BinaryHeap, HashMap},
};

use itertools::Itertools;

pub fn star1(input: &str) -> anyhow::Result<()> {
    let mut room_map = input
        .trim()
        .split("\n\n\n")
        .flat_map(|s| s.split_once("\n\n"))
        .map(|(name, rooms)| {
            (
                name.split('\"').nth(1).unwrap().as_bytes()[0],
                rooms
                    .split_once("\n\n")
                    .map(|(rec, mun)| {
                        (
                            rec.lines()
                                .map(|l| l.as_bytes().iter().collect_vec())
                                .collect_vec(),
                            mun.lines()
                                .map(|l| {
                                    l.bytes()
                                        .map(|b| {
                                            if b == b'#' {
                                                [[None; 4]; 4]
                                            } else {
                                                [[Some(0); 4]; 4]
                                            }
                                        })
                                        .collect_vec()
                                })
                                .collect_vec(),
                        )
                    })
                    .unwrap(),
            )
        })
        .collect::<HashMap<_, _>>();

    // left = 0, up = 1, right = 2, down = 3
    const COORDINATES: [(usize, usize); 4] = [(0, 9), (9, 0), (18, 9), (9, 18)];
    const OFFSETS: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

    let mut i = 0;
    let final_len = loop {
        let times_map = room_map
            .iter()
            .map(|(name, (_, mun))| {
                (
                    *name,
                    (0..4)
                        .map(|d| {
                            let start = COORDINATES[d];
                            let mut dists = vec![vec![[usize::MAX; 4]; mun[0].len()]; mun.len()];
                            let mut visited = vec![vec![[false; 4]; mun[0].len()]; mun.len()];
                            dists[start.1][start.0][d] = 0;
                            let mut queue = BinaryHeap::new();
                            queue.push((Reverse(0), d, start));

                            while let Some((Reverse(l), d, p)) = queue.pop() {
                                if visited[p.1][p.0][d] || dists[p.1][p.0][d] < l {
                                    continue;
                                }

                                visited[p.1][p.0][d] = true;

                                for od in 0..4 {
                                    if od != d
                                        && let Some(ld) = mun[p.1][p.0][d][od]
                                        && dists[p.1][p.0][od] > l + ld
                                    {
                                        dists[p.1][p.0][od] = l + ld;
                                        queue.push((Reverse(l + ld), od, p));
                                    }
                                }

                                let off = OFFSETS[d];

                                if let Some(ny) = p.1.checked_add_signed(off.1)
                                    && ny < mun.len()
                                    && let Some(nx) = p.0.checked_add_signed(off.0)
                                    && nx < mun[0].len()
                                {
                                    let nd = (d + 2) % 4;

                                    if dists[ny][nx][nd] > l + 1 {
                                        dists[ny][nx][nd] = l + 1;
                                        queue.push((Reverse(l + 1), nd, (nx, ny)));
                                    }
                                }
                            }

                            COORDINATES
                                .iter()
                                .enumerate()
                                .map(|(d, (x, y))| {
                                    (dists[*y][*x][d] != usize::MAX).then_some(dists[*y][*x][d])
                                })
                                .collect_array::<4>()
                                .unwrap()
                        })
                        .collect_array::<4>()
                        .unwrap(),
                )
            })
            .collect::<HashMap<_, _>>();

        // Fuck off by one
        if i == 8 + 1 {
            break times_map[&b'T'][0][2].expect("No path?");
        }

        i += 1;

        for name in times_map.keys() {
            let new_mun = room_map.get(name).unwrap().0.iter().map(|row| row.iter().map(|el| *times_map.get(el).unwrap()).collect_vec()).collect_vec();

            room_map.get_mut(name).unwrap().1 = new_mun;
        }
    };

    println!("{}", final_len);

    Ok(())
}

pub fn star2(_: &str) -> anyhow::Result<()> {
    unimplemented!("Day 12 only has one problem!")
}

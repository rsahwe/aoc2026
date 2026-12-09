fn print_board(board: &Vec<Vec<Option<(bool, bool, bool, bool)>>>) {
    board.iter().for_each(|row| {
        row.iter().for_each(|el| {
            print!(
                "{}",
                match el {
                    Some((false, false, false, false)) => '🯋',
                    Some((true, true, false, false)) => '│',
                    Some((false, false, true, true)) => '─',
                    Some((false, true, false, true)) => '╭',
                    Some((false, true, true, false)) => '╮',
                    Some((true, false, true, false)) => '╯',
                    Some((true, false, false, true)) => '╰',
                    None => '.',
                    _ => unreachable!(),
                }
            )
        });
        println!();
    });
}

fn load_board(input: &str) -> (Vec<Vec<Option<(bool, bool, bool, bool)>>>, usize, usize) {
    let w = input.trim().lines().next().unwrap().trim().len() + 2;
    let h = input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .count()
        + 2;

    let mut board = vec![vec![None; w]; h];

    //                  up   down  left  right
    const OBSTRUCTION: (bool, bool, bool, bool) = (false, false, false, false);

    for x in 0..w {
        board[0][x] = Some(OBSTRUCTION);
        board[h - 1][x] = Some(OBSTRUCTION);
    }

    for y in 1..h - 1 {
        board[y][0] = Some(OBSTRUCTION);
        board[y][w - 1] = Some(OBSTRUCTION);
    }

    for (y, row) in input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .enumerate()
    {
        for (x, el) in row.bytes().enumerate() {
            match el {
                b'#' => board[y + 1][x + 1] = Some(OBSTRUCTION),
                b'.' => (),
                b'|' => board[y + 1][x + 1] = Some((true, true, false, false)),
                b'-' => board[y + 1][x + 1] = Some((false, false, true, true)),
                b'F' => board[y + 1][x + 1] = Some((false, true, false, true)),
                b'J' => board[y + 1][x + 1] = Some((true, false, true, false)),
                b'L' => board[y + 1][x + 1] = Some((true, false, false, true)),
                b'7' => board[y + 1][x + 1] = Some((false, true, true, false)),
                _ => unreachable!(),
            }
        }
    }

    (board, w, h)
}

pub fn star1(input: &str) -> anyhow::Result<()> {
    let (mut board, w, h) = load_board(input);

    print_board(&board);

    let mut changed = true;

    while changed {
        changed = false;

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                if board[y][x].is_some() {
                    continue;
                }

                let val = match (
                    board[y - 1][x],
                    board[y + 1][x],
                    board[y][x - 1],
                    board[y][x + 1],
                ) {
                    (_, _, Some((_, _, _, false)), Some((_, _, false, _)))
                    | (Some((_, true, _, _)), Some((true, _, _, _)), _, _) => {
                        (true, true, false, false)
                    }
                    (Some((_, false, _, _)), Some((false, _, _, _)), _, _)
                    | (_, _, Some((_, _, _, true)), Some((_, _, true, _))) => {
                        (false, false, true, true)
                    }
                    (Some((_, false, _, _)), _, Some((_, _, _, false)), _)
                    | (_, Some((true, _, _, _)), _, Some((_, _, true, _))) => {
                        (false, true, false, true)
                    }
                    (_, Some((false, _, _, _)), _, Some((_, _, false, _)))
                    | (Some((_, true, _, _)), _, Some((_, _, _, true)), _) => {
                        (true, false, true, false)
                    }
                    (_, Some((false, _, _, _)), Some((_, _, _, false)), _)
                    | (Some((_, true, _, _)), _, _, Some((_, _, true, _))) => {
                        (true, false, false, true)
                    }
                    (Some((_, false, _, _)), _, _, Some((_, _, false, _)))
                    | (_, Some((true, _, _, _)), Some((_, _, _, true)), _) => {
                        (false, true, true, false)
                    }
                    _ => continue,
                };

                changed = true;

                board[y][x] = Some(val);
            }
        }
    }

    print_board(&board);

    let mut sum = 0;

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            sum += match board[y][x] {
                Some((true, true, false, false)) => 2,
                Some((false, false, true, true)) => 3,
                Some((false, true, false, true)) => 5,
                Some((false, true, true, false)) => 7,
                Some((true, false, false, true)) => 11,
                Some((true, false, true, false)) => 13,
                _ => continue,
            } * (1 + (x - 1) * 1000 + (y - 1));
        }
    }

    println!("{}", sum);

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    let (mut board, w, h) = load_board(input);

    let mut dst = vec![vec![(1, (0, 0)); w]; h];

    dst.iter_mut().enumerate().for_each(|(y, row)| row.iter_mut().enumerate().for_each(|(x, el)| el.1 = (x, y)));

    fn dst_lookup(dst: &Vec<Vec<(usize, (usize, usize))>>, mut el: (usize, usize)) -> (usize, usize) {
        while dst[el.1][el.0].1 != el {
            el = dst[el.1][el.0].1;
        }
        el
    }

    fn dst_merge(dst: &mut Vec<Vec<(usize, (usize, usize))>>, a: (usize, usize), b: (usize, usize)) {
        let a = dst_lookup(dst, a);
        let b = dst_lookup(dst, b);
        if a == b { return; }
        if dst[a.1][a.0].0 > dst[b.1][b.0].0 {
            dst[b.1][b.0].1 = a;
        } else {
            dst[a.1][a.0].1 = b;
            dst[b.1][b.0].0 = dst[b.1][b.0].0.max(dst[a.1][a.0].0 + 1);
        }
    }

    for y in 1..h-1 {
        for x in 1..w-1 {
            match board[y][x] {
                Some((true, true, false, false)) => {
                    dst_merge(&mut dst, (x, y-1), (x, y+1));
                    dst_merge(&mut dst, (x, y), (x, y+1));
                },
                Some((false, false, true, true)) => {
                    dst_merge(&mut dst, (x-1, y), (x+1, y));
                    dst_merge(&mut dst, (x, y), (x-1, y));
                }
                Some((false, true, false, true)) => {
                    dst_merge(&mut dst, (x+1, y), (x, y+1));
                    dst_merge(&mut dst, (x, y), (x, y+1));
                }
                Some((false, true, true, false)) => {
                    dst_merge(&mut dst, (x-1, y), (x, y+1));
                    dst_merge(&mut dst, (x, y), (x, y+1));
                }
                Some((true, false, false, true)) => {
                    dst_merge(&mut dst, (x, y-1), (x+1, y));
                    dst_merge(&mut dst, (x, y), (x+1, y));
                }
                Some((true, false, true, false)) => {
                    dst_merge(&mut dst, (x, y-1), (x-1, y));
                    dst_merge(&mut dst, (x, y), (x-1, y));
                }
                _ => (),
            }
        }
    }

    print_board(&board);

    let mut changed = true;

    while changed {
        changed = false;

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                if board[y][x].is_some() {
                    continue;
                }

                let dsts = (dst_lookup(&dst, (x, y-1)), dst_lookup(&dst, (x, y+1)), dst_lookup(&dst, (x-1, y)), dst_lookup(&dst, (x+1, y)));

                let val = match (
                    board[y - 1][x].map(|(_, b, _, _)| b),
                    board[y + 1][x].map(|(b, _, _, _)| b),
                    board[y][x - 1].map(|(_, _, _, b)| b),
                    board[y][x + 1].map(|(_, _, b, _)| b),
                ) {
                    (_, _, Some(false), Some(false)) | (Some(true), Some(true), _, _) => (true, true, false, false),

                    (Some(false), Some(false), _, _) | (_, _, Some(true), Some(true)) => (false, false, true, true),

                    (Some(false), _, Some(false), _) | (_, Some(true), _, Some(true)) => (false, true, false, true),

                    (_, Some(false), _, Some(false)) | (Some(true), _, Some(true), _) => (true, false, true, false),

                    (_, Some(false), Some(false), _) | (Some(true), _, _, Some(true)) => (true, false, false, true),

                    (Some(false), _, _, Some(false)) | (_, Some(true), Some(true), _) => (false, true, true, false),

                    (Some(true), _, Some(false), _) if dsts.0 == dsts.3 => (true, true, false, false),
                    (Some(true), _, _, Some(false)) if dsts.0 == dsts.2 => (true, true, false, false),
                    (_, Some(true), Some(false), _) if dsts.1 == dsts.3 => (true, true, false, false),
                    (_, Some(true), _, Some(false)) if dsts.1 == dsts.2 => (true, true, false, false),

                    (Some(false), _, Some(true), _) if dsts.2 == dsts.1 => (false, false, true, true),
                    (_, Some(false), Some(true), _) if dsts.2 == dsts.0 => (false, false, true, true),
                    (Some(false), _, _, Some(true)) if dsts.3 == dsts.1 => (false, false, true, true),
                    (_, Some(false), _, Some(true)) if dsts.3 == dsts.0 => (false, false, true, true),

                    (Some(false), _, _, Some(true)) if dsts.3 == dsts.2 => (false, true, false, true),
                    (_, _, Some(false), Some(true)) if dsts.3 == dsts.0 => (false, true, false, true),
                    (Some(false), Some(true), _, _) if dsts.1 == dsts.2 => (false, true, false, true),
                    (_, Some(true), Some(false), _) if dsts.1 == dsts.0 => (false, true, false, true),

                    (Some(true), Some(false), _, _) if dsts.0 == dsts.3 => (true, false, true, false),
                    (Some(true), _, _, Some(false)) if dsts.0 == dsts.1 => (true, false, true, false),
                    (_, Some(false), Some(true), _) if dsts.2 == dsts.3 => (true, false, true, false),
                    (_, _, Some(true), Some(false)) if dsts.2 == dsts.1 => (true, false, true, false),

                    (Some(true), Some(false), _, _) if dsts.0 == dsts.2 => (true, false, false, true),
                    (Some(true), _, Some(false), _) if dsts.0 == dsts.1 => (true, false, false, true),
                    (_, Some(false), _, Some(true)) if dsts.3 == dsts.2 => (true, false, false, true),
                    (_, _, Some(false), Some(true)) if dsts.3 == dsts.1 => (true, false, false, true),

                    (Some(false), Some(true), _, _) if dsts.1 == dsts.3 => (false, true, true, false),
                    (_, Some(true), _, Some(false)) if dsts.1 == dsts.0 => (false, true, true, false),
                    (Some(false), _, Some(true), _) if dsts.2 == dsts.3 => (false, true, true, false),
                    (_, _, Some(true), Some(false)) if dsts.2 == dsts.0 => (false, true, true, false),

                    _ => continue,
                };

                changed = true;

                board[y][x] = Some(val);

                match board[y][x] {
                    Some((true, true, false, false)) => {
                        dst_merge(&mut dst, (x, y-1), (x, y+1));
                        dst_merge(&mut dst, (x, y), (x, y+1));
                    },
                    Some((false, false, true, true)) => {
                        dst_merge(&mut dst, (x-1, y), (x+1, y));
                        dst_merge(&mut dst, (x, y), (x-1, y));
                    }
                    Some((false, true, false, true)) => {
                        dst_merge(&mut dst, (x+1, y), (x, y+1));
                        dst_merge(&mut dst, (x, y), (x, y+1));
                    }
                    Some((false, true, true, false)) => {
                        dst_merge(&mut dst, (x-1, y), (x, y+1));
                        dst_merge(&mut dst, (x, y), (x, y+1));
                    }
                    Some((true, false, false, true)) => {
                        dst_merge(&mut dst, (x, y-1), (x+1, y));
                        dst_merge(&mut dst, (x, y), (x+1, y));
                    }
                    Some((true, false, true, false)) => {
                        dst_merge(&mut dst, (x, y-1), (x-1, y));
                        dst_merge(&mut dst, (x, y), (x-1, y));
                    }
                    _ => (),
                }
            }
        }
    }

    print_board(&board);

    let mut sum = 0;

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            sum += match board[y][x] {
                Some((true, true, false, false)) => 2,
                Some((false, false, true, true)) => 3,
                Some((false, true, false, true)) => 5,
                Some((false, true, true, false)) => 7,
                Some((true, false, false, true)) => 11,
                Some((true, false, true, false)) => 13,
                _ => continue,
            } * (1 + (x - 1) * 1000 + (y - 1));
        }
    }

    println!("{}", sum);

    Ok(())
}

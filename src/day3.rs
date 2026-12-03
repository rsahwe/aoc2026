fn board(input: &str) -> (Vec<Vec<bool>>, usize, usize) {
    let board = input
        .trim()
        .lines()
        .map(|l| {
            l.trim().as_bytes().iter().filter_map(|b| {
                Some(match *b {
                    b'#' => true,
                    b'.' => false,
                    _ => None?,
                })
            }).collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let w = board[0].len();
    let h = board.len();

    (board, w, h)
}

pub fn star1(input: &str) -> anyhow::Result<()> {
    let (board, w, h) = board(input);

    let mut count = 0;

    for y in 0..h-1 {
        for x in 0..w-1 {
            if !board[y][x] { continue; }

            for s in 1..(w-x).min(h-y) {
                if board[y][x+s] & board[y+s][x] & board[y+s][x+s] { count += 1; }
            }
        }
    }

    println!("{}", count);

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    let (board, w, h) = board(input);

    let mut count = 0;

    for y in 0..h-1 {
        for x in 0..w-1 {
            if !board[y][x] { continue; }

            for s in 1..(w-x).min(h-y) {
                for dy in 0..(x+1).min(h-y-s) {
                    if board[y+dy][x+s] & board[y+s][x-dy] & board[y+s+dy][x+s-dy] { count += 1; }
                }
            }
        }
    }

    println!("{}", count);

    Ok(())
}

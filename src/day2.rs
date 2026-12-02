use anyhow::Context as _;

const OFFSET_MAP: [[usize; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

pub fn star1(input: &str) -> anyhow::Result<()> {
    println!(
        "{}",
        input
            .trim()
            .as_bytes()
            .iter()
            .filter_map(|b| Some(match *b {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => None?,
            }))
            .fold((0, 0), |(l, m), o| (
                l + OFFSET_MAP[m][o],
                o
            ))
            .0
    );

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    let counts = input
        .trim()
        .as_bytes()
        .iter()
        .try_fold((0, 0, 0, 0, 0, 0), |(r, o, y, g, b, v), n| Some(match *n {
            b'r' => (r + 1, o, y, g, b, v),
            b'o' => (r, o + 1, y, g, b, v),
            b'y' => (r, o, y + 1, g, b, v),
            b'g' => (r, o, y, g + 1, b, v),
            b'b' => (r, o, y, g, b + 1, v),
            b'v' => (r, o, y, g, b, v + 1),
            _ => None?,
        })).context("invalid character in input")?;

    println!("{}", counts.0 * 6 + counts.1 * 6 + counts.2 * 6 + counts.3 * 6 + counts.4 * 6 + counts.5 * 6 - 5);

    Ok(())
}

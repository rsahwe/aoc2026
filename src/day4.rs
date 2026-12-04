#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

use Color::*;

fn read_barcode(input: &str) -> Vec<Option<Color>> {
    input
        .trim()
        .as_bytes()
        .iter()
        .filter_map(|c| {
            Some(match *c {
                b'r' => Some(R),
                b'o' => Some(O),
                b'y' => Some(Y),
                b'g' => Some(G),
                b'b' => Some(B),
                b'v' => Some(V),
                b'?' => None,
                _ => None?,
            })
        })
        .collect::<Vec<_>>()
}

fn check_barcode(barcode: Vec<Option<Color>>) -> usize {
    (1..barcode.len())
        .find(|l| {
            let mut instructions = vec![None; *l];

            barcode
                .iter()
                .enumerate()
                .filter_map(|(i, v)| v.map(|v| (i % l, v)))
                .all(|(i, v)| instructions[i].replace(v).is_none_or(|i| i == v))
        })
        .unwrap_or(barcode.len())
}

pub fn star1(input: &str) -> anyhow::Result<()> {
    println!(
        "{}",
        input
            .trim()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(read_barcode)
            .map(check_barcode)
            .sum::<usize>()
    );

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    println!("{}", check_barcode(read_barcode(input)));

    Ok(())
}

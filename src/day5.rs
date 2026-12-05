use std::{
    collections::{HashSet, VecDeque},
    iter,
    str::FromStr,
};

#[derive(Clone, Copy, Debug, Hash)]
enum Op {
    Char(u8),
    Times(u8),
    Divide(u8),
    Map(u8, u8),
    Oct,
    Bksp,
}

use Op::*;

impl FromStr for Op {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.as_bytes();

        Ok(match s {
            b"oct" => Self::Oct,
            b"bksp" => Self::Bksp,
            s if s.len() == 1 && s[0].is_ascii_digit() => Self::Char(s[0] - b'0'),
            s if s.len() == 2 && s[0] == b'*' && s[1].is_ascii_digit() => Self::Times(s[1] - b'0'),
            s if s.len() == 2 && s[0] == b'/' && s[1].is_ascii_digit() => Self::Divide(s[1] - b'0'),
            s if s.len() == 4
                && &s[1..3] == b"->"
                && s[0].is_ascii_digit()
                && s[3].is_ascii_digit() =>
            {
                Self::Map(s[0] - b'0', s[3] - b'0')
            }
            _ => Err(Self::Err::msg("Wrong button!"))?,
        })
    }
}

impl Op {
    fn apply(self, v: u64) -> Option<u64> {
        let v = match self {
            Char(c) => v * 10 + c as u64,
            Times(c) => v * c as u64,
            Divide(c) => v / c as u64,
            Map(a, b) => {
                let mut nv = v;
                iter::from_fn(|| (nv != 0).then(|| (nv % 10, nv /= 10).0))
                    .chain((v == 0).then_some(v))
                    .map(|c| if c == a as u64 { b as u64 } else { c })
                    .fold((0, 1), |(v, m), n| (v + n * m, m * 10))
                    .0
            }
            Oct => {
                let mut i = 0;
                iter::from_fn(|| (v >> i != 0).then_some(((v >> i) & 7, i += 3).0))
                    .chain((v == 0).then_some(v))
                    .fold((0, 1), |(v, m), n| (v + n * m, m * 10))
                    .0
            }
            Bksp => v / 10,
        };

        if v > 9999 { None } else { Some(v) }
    }
}

fn parse_buttons(input: &str) -> Vec<Op> {
    input
        .trim()
        .split(' ')
        .map(|b| b.trim_matches(['[', ']']))
        .flat_map(Op::from_str)
        .collect::<Vec<_>>()
}

fn possible_sum(input: &str, max_t: usize) -> u64 {
    let buttons = parse_buttons(input);

    let mut hs = HashSet::new();
    let mut q = VecDeque::new();
    hs.insert(0);
    q.push_back((0, 0));

    while let Some((t, v)) = q.pop_front() {
        for op in buttons.iter().copied() {
            let Some(v) = op.apply(v) else {
                continue;
            };

            if hs.insert(v) && t + 1 != max_t {
                q.push_back((t + 1, v));
            }
        }
    }

    hs.into_iter().sum()
}

pub fn star1(input: &str) -> anyhow::Result<()> {
    println!("{}", possible_sum(input, 3));

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    println!("{}", possible_sum(input, usize::MAX));

    Ok(())
}

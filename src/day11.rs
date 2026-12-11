use std::collections::BTreeSet;

use intrval::{Interval, OneOrPair, SetOps};
use itertools::Itertools;

pub fn star1(input: &str) -> anyhow::Result<()> {
    Ok(println!(
        "{}",
        input
            .trim()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .fold(2026, |acc, l| {
                let rest = l.split_once("acc = ").unwrap().1;
                if let Some((op, cond)) = rest.split_once(" if acc ") {
                    let (cop, cnum) = cond.split_once(" ").unwrap();
                    let cnum = cnum.parse::<isize>().unwrap();
                    let cval = match cop {
                        "<" => acc < cnum,
                        ">" => acc > cnum,
                        _ => unreachable!(),
                    };
                    if cval {
                        if let Some((num, _)) = op.split_once(" - ") {
                            num.parse::<isize>().unwrap() - acc
                        } else {
                            op.split_once(" + ").unwrap().1.parse::<isize>().unwrap() + acc
                        }
                    } else {
                        acc
                    }
                } else {
                    if let Some((num, _)) = rest.split_once(" - ") {
                        num.parse::<isize>().unwrap() - acc
                    } else {
                        rest.split_once(" + ").unwrap().1.parse::<isize>().unwrap() + acc
                    }
                }
            })
    ))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Instruction {
    op: u8,
    num: i128,
    cond: Option<(u8, i128)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct NumRange {
    range: Interval<i128>,
    count: u128,
    id: usize,
}

impl PartialOrd for NumRange {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for NumRange {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let (l, r) = (match self.range {
            Interval::Empty => unreachable!(),
            Interval::LessThan(r) => (i128::MIN, r-1),
            Interval::LessThanOrEqual(r) => (i128::MIN, r),
            Interval::GreaterThanOrEqual(l) => (l, i128::MAX),
            Interval::GreaterThan(l) => (l+1, i128::MAX),
            Interval::Open((l, r)) => (l+1, r-1),
            Interval::LeftOpen((l, r)) => (l+1, r),
            Interval::RightOpen((l, r)) => (l, r-1),
            Interval::Closed((l, r)) => (l, r),
            Interval::Full => (i128::MIN, i128::MAX),
        }, match other.range {
            Interval::Empty => unreachable!(),
            Interval::LessThan(r) => (i128::MIN, r-1),
            Interval::LessThanOrEqual(r) => (i128::MIN, r),
            Interval::GreaterThanOrEqual(l) => (l, i128::MAX),
            Interval::GreaterThan(l) => (l+1, i128::MAX),
            Interval::Open((l, r)) => (l+1, r-1),
            Interval::LeftOpen((l, r)) => (l+1, r),
            Interval::RightOpen((l, r)) => (l, r-1),
            Interval::Closed((l, r)) => (l, r),
            Interval::Full => (i128::MIN, i128::MAX),
        });

        l.cmp(&r).then_with(|| self.id.cmp(&other.id))
    }
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    let instrs = input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let rest = l.split_once("acc = ").unwrap().1;
            if let Some((op, cond)) = rest.split_once(" if acc ") {
                let (cop, cnum) = cond.split_once(" ").unwrap();
                let cnum = cnum.parse::<i128>().unwrap();
                if let Some((num, _)) = op.split_once(" - ") {
                    Instruction {
                        num: num.parse::<i128>().unwrap(),
                        op: b'-',
                        cond: Some((cop.as_bytes()[0], cnum)),
                    }
                } else {
                    Instruction {
                        num: op.split_once(" + ").unwrap().1.parse::<i128>().unwrap(),
                        op: b'+',
                        cond: Some((cop.as_bytes()[0], cnum)),
                    }
                }
            } else {
                if let Some((num, _)) = rest.split_once(" - ") {
                    Instruction {
                        num: num.parse::<i128>().unwrap(),
                        op: b'-',
                        cond: None,
                    }
                } else {
                    Instruction {
                        num: rest.split_once(" + ").unwrap().1.parse::<i128>().unwrap(),
                        op: b'+',
                        cond: None,
                    }
                }
            }
        })
        .collect_vec();

    let mut ranges = BTreeSet::new();

    let mut id = 0;

    ranges.insert(NumRange { count: 1, range: Interval::Full, id: (id, id += 1).0 });

    for instr in instrs {
        let mut next_ranges = BTreeSet::new();

        for mut range in ranges {
            if let Some((cop, cnum)) = instr.cond {
                match cop {
                    b'<' => {
                        if let Ok(OneOrPair::One(new_range)) = range.range.difference(Interval::LessThan(cnum)) {
                            next_ranges.insert(NumRange { range: new_range, count: range.count, id: (id, id += 1).0 });
                        }

                        range.range = match range.range.difference(Interval::GreaterThanOrEqual(cnum)) {
                            Ok(OneOrPair::One(range)) => range,
                            Err(_) => continue,
                            _ => unreachable!(),
                        };
                    },
                    b'>' => {
                        if let Ok(OneOrPair::One(new_range)) = range.range.difference(Interval::GreaterThan(cnum)) {
                            next_ranges.insert(NumRange { range: new_range, count: range.count, id: (id, id += 1).0 });
                        }

                        range.range = match range.range.difference(Interval::LessThanOrEqual(cnum)) {
                            Ok(OneOrPair::One(range)) => range,
                            Err(_) => continue,
                            _ => unreachable!(),
                        };
                    },
                    _ => unreachable!(),
                }
            }

            let new_range = match instr.op {
                b'+' => {
                    NumRange { range: range.range.map(|r| r + instr.num).reduce(), count: range.count, id: (id, id += 1).0 }
                },
                b'-' => {
                    NumRange { range: range.range.reverse().map(|r| instr.num - r).reduce(), count: range.count, id: (id, id += 1).0 }
                },
                _ => unreachable!(),
            };

            if !new_range.range.is_empty() {
                next_ranges.insert(new_range);
            }
        }

        ranges = BTreeSet::new();

        while !next_ranges.is_empty() {
            if next_ranges.len() == 1 {
                ranges.insert(next_ranges.pop_first().unwrap());
                break;
            }

            let first = next_ranges.pop_first().unwrap();
            let second = next_ranges.pop_first().unwrap();

            if let Ok(OneOrPair::One(only_first) | OneOrPair::Pair((only_first, _))) = first.range.difference(second.range) {
                let only_first = only_first.reduce();
                if !only_first.is_empty() {
                    ranges.insert(NumRange { range: only_first, count: first.count, id: (id, id += 1).0 });
                }
            }

            if let Ok(OneOrPair::Pair((_, only_first))) = first.range.difference(second.range) {
                let only_first = only_first.reduce();
                if !only_first.is_empty() {
                    next_ranges.insert(NumRange { range: only_first, count: first.count, id: (id, id += 1).0 });
                }
            }

            if let Ok(both) = first.range.intersect(second.range) {
                let both = both.reduce();
                if !both.is_empty() {
                    next_ranges.insert(NumRange { range: both, count: first.count + second.count, id: (id, id += 1).0 });
                }
            }

            if let Ok(OneOrPair::One(only_second) | OneOrPair::Pair((_, only_second))) = second.range.difference(first.range) {
                let only_second = only_second.reduce();
                if !only_second.is_empty() {
                    next_ranges.insert(NumRange { range: only_second, count: second.count, id: (id, id += 1).0 });
                }
            }
        }
    }

    println!("{}", ranges.into_iter().find_map(|r| r.range.contains(&2026).then_some(r.count)).unwrap());

    Ok(())
}

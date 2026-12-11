use std::collections::HashSet;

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
    num: isize,
    cond: Option<(u8, isize)>,
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    let instrs = input
        .trim()
        .lines()
        .rev()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let rest = l.split_once("acc = ").unwrap().1;
            if let Some((op, cond)) = rest.split_once(" if acc ") {
                let (cop, cnum) = cond.split_once(" ").unwrap();
                let cnum = cnum.parse::<isize>().unwrap();
                if let Some((num, _)) = op.split_once(" - ") {
                    Instruction {
                        num: num.parse::<isize>().unwrap(),
                        op: b'-',
                        cond: Some((cop.as_bytes()[0], cnum)),
                    }
                } else {
                    Instruction {
                        num: op.split_once(" + ").unwrap().1.parse::<isize>().unwrap(),
                        op: b'+',
                        cond: Some((cop.as_bytes()[0], cnum)),
                    }
                }
            } else {
                if let Some((num, _)) = rest.split_once(" - ") {
                    Instruction {
                        num: num.parse::<isize>().unwrap(),
                        op: b'-',
                        cond: None,
                    }
                } else {
                    Instruction {
                        num: rest.split_once(" + ").unwrap().1.parse::<isize>().unwrap(),
                        op: b'+',
                        cond: None,
                    }
                }
            }
        })
        .collect_vec();

    let mut hs = HashSet::new();

    fn recursive_do(instrs: &[Instruction], hs: &mut HashSet<isize>, num: isize) {
        if instrs.is_empty() {
            hs.insert(num);
        } else {
            let ([instr], instrs) = instrs.split_at(1) else {
                unreachable!()
            };

            match instr.cond {
                Some((cop, cnum)) => {
                    if match cop {
                        b'<' => num >= cnum,
                        b'>' => num <= cnum,
                        _ => unreachable!(),
                    } {
                        recursive_do(instrs, hs, num);
                    }
                    let new_num = match instr.op {
                        b'+' => num - instr.num,
                        b'-' => instr.num - num,
                        _ => unreachable!(),
                    };
                    if match cop {
                        b'<' => new_num < cnum,
                        b'>' => new_num > cnum,
                        _ => unreachable!(),
                    } {
                        recursive_do(instrs, hs, new_num);
                    }
                }
                None => match instr.op {
                    b'+' => recursive_do(instrs, hs, num - instr.num),
                    b'-' => recursive_do(instrs, hs, instr.num - num),
                    _ => unreachable!(),
                },
            }
        }
    }

    recursive_do(&instrs, &mut hs, 2026);

    println!("{}", hs.len());

    Ok(())
}

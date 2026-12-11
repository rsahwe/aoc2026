use std::collections::HashSet;

use z3::{Solver, ast::{Bool, Int}};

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

pub fn star2(input: &str) -> anyhow::Result<()> {
    let solver = Solver::new();

    let i2026 = Int::new_const("2026");

    solver.assert(input
            .trim()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .fold(i2026.clone(), |acc, l| {
                let rest = l.split_once("acc = ").unwrap().1;
                if let Some((op, cond)) = rest.split_once(" if acc ") {
                    let (cop, cnum) = cond.split_once(" ").unwrap();
                    let cnum = cnum.parse::<i64>().unwrap();
                    let cval = match cop {
                        "<" => acc.lt(cnum),
                        ">" => acc.gt(cnum),
                        _ => unreachable!(),
                    };
                    cval.ite(&if let Some((num, _)) = op.split_once(" - ") {
                        num.parse::<i64>().unwrap() - &acc
                    } else {
                        op.split_once(" + ").unwrap().1.parse::<i64>().unwrap() + &acc
                    }, &acc)
                } else {
                    if let Some((num, _)) = rest.split_once(" - ") {
                        num.parse::<i64>().unwrap() - acc
                    } else {
                        rest.split_once(" + ").unwrap().1.parse::<i64>().unwrap() + acc
                    }
                }
            }).eq(2026));

    println!("{}", solver.into_solutions([i2026], false).map(|i| i[0].as_i64()).collect::<HashSet<_>>().len());

    Ok(())
}

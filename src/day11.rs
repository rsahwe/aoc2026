use std::collections::HashSet;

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
    Ok(println!("{}", input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .rev()
        .fold(HashSet::from([2026]), |accs, l| {
            let mut new_nums = HashSet::new();
            let rest = l.split_once("acc = ").unwrap().1;
            if let Some((op, cond)) = rest.split_once(" if acc ") {
                let (cop, cnum) = cond.split_once(" ").unwrap();
                let cnum = cnum.parse::<isize>().unwrap();
                let (op, num) = if let Some((num, _)) = op.split_once(" - ") {
                    ("-", num.parse::<isize>().unwrap())
                } else {
                    ("+", op.split_once(" + ").unwrap().1.parse::<isize>().unwrap())
                };

                for new_num in accs {
                    if match cop {
                        ">" => new_num <= cnum,
                        "<" => new_num >= cnum,
                        _ => unreachable!(),
                    } {
                        new_nums.insert(new_num);
                    }
                    let new_num = match op {
                        "+" => new_num - num,
                        "-" => num - new_num,
                        _ => unreachable!(),
                    };
                    if match cop {
                        ">" => new_num > cnum,
                        "<" => new_num < cnum,
                        _ => unreachable!(),
                    } {
                        new_nums.insert(new_num);
                    }
                }
            } else {
                let (op, num) = if let Some((num, _)) = rest.split_once(" - ") {
                    ("-", num.parse::<isize>().unwrap())
                } else {
                    ("+", rest.split_once(" + ").unwrap().1.parse::<isize>().unwrap())
                };

                for new_num in accs {
                    let new_num = match op {
                        "+" => new_num - num,
                        "-" => num - new_num,
                        _ => unreachable!(),
                    };

                    new_nums.insert(new_num);
                }
            }

            new_nums
        }).len()))
}

use std::collections::HashMap;

pub fn star1(input: &str) -> anyhow::Result<()> {
    let seed = input.lines().next().unwrap().split_once(": ").unwrap().1;
    let start = input
        .lines()
        .nth(1)
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()?;
    let length = input
        .lines()
        .nth(2)
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()?;

    let mut seed = seed.as_bytes().to_vec();

    let mut i = 0;

    while seed.len() <= start - 1 + length {
        i += 1;
        (i - 1..i + i - 1).rev().for_each(|i| seed.push(seed[i]));
    }

    println!(
        "{}",
        str::from_utf8(&seed[start - 1..(start - 1 + length)])?
    );

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    let seed = input.lines().next().unwrap().split_once(": ").unwrap().1;
    let start = input
        .lines()
        .nth(1)
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()?
        + 100000000000000;
    let length = input
        .lines()
        .nth(2)
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()?;

    let mut ranges_map = HashMap::new();
    let mut curr_len = seed.len();

    let mut i = 0;

    while curr_len <= start - 1 + length {
        i += 1;
        ranges_map.insert(curr_len..curr_len + i, i - 1..i + i - 1);
        curr_len += i;
    }

    (start - 1..start - 1 + length).for_each(|mut p| {
        loop {
            match ranges_map.keys().find(|r| r.contains(&p)) {
                Some(r) => {
                    let nr = ranges_map.get(r).unwrap();
                    p = nr.end - 1 - (p - r.start)
                }
                None => {
                    print!("{}", seed.chars().nth(p).unwrap());
                    break;
                }
            }
        }
    });
    println!();

    Ok(())
}

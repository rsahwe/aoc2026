use std::{cmp::Reverse, collections::HashMap};

pub fn star1(input: &str) -> anyhow::Result<()> {
    println!(
        "{}",
        input
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .flat_map(str::parse::<usize>)
            .fold(HashMap::new(), |mut hm, el| {
                *hm.entry(el).or_insert(0usize) += 1;
                hm
            })
            .into_iter()
            .collect::<Vec<_>>()
            .select_nth_unstable_by_key(3, |(_, c)| Reverse(*c))
            .0
            .iter()
            .map(|(v, _)| *v)
            .product::<usize>()
    );

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    println!(
        "{}",
        input
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .flat_map(str::parse::<usize>)
            .fold(HashMap::new(), |mut hm, el| {
                *hm.entry(el).or_insert(0usize) += 1;
                hm
            })
            .into_iter()
            .collect::<Vec<_>>()
            .select_nth_unstable_by_key(3, |(_, c)| *c)
            .0
            .iter()
            .map(|(v, _)| *v)
            .product::<usize>()
    );

    Ok(())
}

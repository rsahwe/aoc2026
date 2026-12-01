use std::collections::HashMap;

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
            .fold([(usize::MIN, usize::MIN); 3], |[a, b, c], v| match () {
                _ if v.1 > a.1 => [v, a, b],
                _ if v.1 > b.1 => [a, v, b],
                _ if v.1 > c.1 => [a, b, v],
                _ => [a, b, c],
            })
            .into_iter()
            .map(|(v, _)| v)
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
            .fold([(usize::MAX, usize::MAX); 3], |[a, b, c], v| match () {
                _ if v.1 < a.1 => [v, a, b],
                _ if v.1 < b.1 => [a, v, b],
                _ if v.1 < c.1 => [a, b, v],
                _ => [a, b, c],
            })
            .into_iter()
            .map(|(v, _)| v)
            .product::<usize>()
    );

    Ok(())
}

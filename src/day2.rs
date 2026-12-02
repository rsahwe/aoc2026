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
                l + (5 + o - m) % 6 + 1,
                o
            ))
            .0
    );

    Ok(())
}

pub fn star2(input: &str) -> anyhow::Result<()> {
    println!("{}", input.trim().len() * 6 - 5);

    Ok(())
}

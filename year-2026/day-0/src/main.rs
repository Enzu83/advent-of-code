use anyhow;

use std::{fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;

    solve(input)?;

    Ok(())
}

fn solve(_input: String) -> anyhow::Result<()> {
    Ok(())
}

use anyhow;

use std::{collections::HashMap, fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;

    solve(input)?;

    Ok(())
}

fn solve(input: String) -> anyhow::Result<()> {
    let mut occurences = HashMap::new();

    for line in input.lines() {
        let id = line.parse::<u32>()?;
        occurences.entry(id).and_modify(|counter| *counter += 1).or_insert(1);
    }

    let mut occurences: Vec<_> = occurences.into_iter().collect();
    occurences.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));

    let most_common = occurences.iter()
        .take(3)
        .map(|(id, _)| id)
        .fold(1, |acc, id| acc * id);

    occurences.reverse();

    let least_common = occurences.iter()
        .take(3)
        .map(|(id, _)| id)
        .fold(1, |acc, id| acc * id);
    
    println!("Three most common IDs multiplication: {}", most_common);
    println!("Three least common IDs multiplication: {}", least_common);

    Ok(())
}

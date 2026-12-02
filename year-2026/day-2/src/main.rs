use anyhow::{self, bail};

use std::{cmp::Ordering, fs, io::Read};

const SEQUENCE: &'static str = "roygbv";

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;

    solve(input)?;

    Ok(())
}

fn solve(input: String) -> anyhow::Result<()> {
    let total_distance = compute_total_distance(&input, SEQUENCE)?;
    println!("Total distance: {}", total_distance);

    let max_distance = compute_max_distance(&input, SEQUENCE)?;
    println!("Max distance: {}", max_distance);

    Ok(())
}

fn compute_total_distance(program: &str, sequence: &str) -> anyhow::Result<usize> {
    let mut total_distance = 0;

    let Some(mut current) = sequence.chars().next() else {
        bail!("empty sequence")
    };

    for next in program.trim().chars() {
        total_distance += distance_to_waypoint(current, next)?;
        current = next;
    }

    Ok(total_distance)
}

fn distance_to_waypoint(current: char, next: char) -> anyhow::Result<usize> {
    let Some(current_idx) = SEQUENCE.find(current) else {
        bail!("couldn't find current waypoint {} in sequence {}", current, SEQUENCE)
    };

    let Some(next_idx) = SEQUENCE.find(next) else {
        bail!("couldn't find next waypoint {} in sequence {}", next, SEQUENCE)
    };

    Ok(match current_idx.cmp(&next_idx) {
        Ordering::Less => next_idx - current_idx,
        Ordering::Equal => SEQUENCE.len(),
        Ordering::Greater => SEQUENCE.len() - current_idx + next_idx,
    })
}

fn compute_max_distance(input: &str, sequence: &str) -> anyhow::Result<usize> {
    let mut input: Vec<_> = input.trim().chars().collect();
    input.sort_by(|a, b| color_index(*a, sequence).cmp(&color_index(*b, sequence)));

    let input: String = input.into_iter().collect();

    Ok(compute_total_distance(&input, sequence)?)
}

fn color_index(color: char, sequence: &str) -> usize {
    let idx = sequence.find(color).unwrap_or(0);
    
    match idx {
        0 => 0,
        other => SEQUENCE.len() - other,
    }
}

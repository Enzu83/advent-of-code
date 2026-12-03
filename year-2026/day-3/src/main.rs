use anyhow;

use std::{collections::HashSet, fs, io::Read};

const TREE: char = '#';

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;

    solve(input)?;

    Ok(())
}

fn solve(input: String) -> anyhow::Result<()> {
    let forest = Forest::new(&input);
    println!("Non-rotated squares: {}", forest.count_squares(false));
    println!("All squares: {}", forest.count_squares(true));

    Ok(())
}

#[derive(PartialEq, Eq, Hash)]
struct Tree(i32, i32);

struct Forest {
    // sorted by row, col
    trees: Vec<Tree>,
}

impl Forest {
    pub fn new(map: &str) -> Self {
        let trees: Vec<_> = map
            .trim()
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .filter(|(_, char)| *char == TREE)
                    .map(move |(col, _)| Tree(row.try_into().unwrap(), col.try_into().unwrap()))
            })
            .collect();

        Self { trees }
    }

    pub fn count_squares(&self, allow_rotated: bool) -> usize {
        let tree_set: HashSet<_> = self.trees.iter().collect();

        let mut squares = 0;

        for (idx, top_left) in self.trees.iter().enumerate() {
            for top_right in self
                .trees
                .iter()
                .skip(idx + 1)
                .filter(|top_right_candidate| {
                    Forest::is_top_right_candidate(top_right_candidate, top_left, allow_rotated)
                })
            {
                let delta = (top_right.1 - top_left.1, top_right.0 - top_left.0);

                let bottom_left = Tree(top_left.0 + delta.0, top_left.1 - delta.1);
                let bottom_right = Tree(top_right.0 + delta.0, top_right.1 - delta.1);

                if tree_set.contains(&bottom_left) && tree_set.contains(&bottom_right) {
                    squares += 1;
                }
            }
        }
        squares
    }

    fn is_top_right_candidate(candidate: &Tree, top_left: &Tree, allow_rotated: bool) -> bool {
        candidate.0 >= top_left.0
            && candidate.1 > top_left.1
            && (allow_rotated || candidate.0 == top_left.0)
    }
}

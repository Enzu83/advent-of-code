use anyhow;

use std::{collections::HashSet, fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;

    solve(input)?;

    Ok(())
}

fn solve(input: String) -> anyhow::Result<()> {
    let instructions: usize = input
        .trim()
        .lines()
        .map(|line| Barcode::from(line).instructions())
        .sum();

    let combined_barcode_instructions =
        Barcode::from(input.replace('\n', "").as_ref()).instructions();

    println!("Number of instructions: {}", instructions);
    println!(
        "Combined barcode instructions: {}",
        combined_barcode_instructions
    );

    Ok(())
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Color {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::RED),
            'o' => Ok(Self::ORANGE),
            'y' => Ok(Self::YELLOW),
            'g' => Ok(Self::GREEN),
            'b' => Ok(Self::BLUE),
            'v' => Ok(Self::VIOLET),
            _ => Err(()),
        }
    }
}

struct Barcode(Vec<Option<Color>>);

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        Self(value.chars().map(|c| c.try_into().ok()).collect())
    }
}

impl Barcode {
    pub fn instructions(&self) -> usize {
        let distinct_colors = self.distinct_colors();

        // barcodes like ????? or ?r???? need only one color
        if distinct_colors <= 1 {
            return 1;
        }

        // a pattern with less distinct colors than the barcode cannot print the barcode
        for length in distinct_colors..self.0.len() {
            let mut pattern = vec![None; length];

            let mut chunks = self.0.chunks_exact(length);

            // the pattern must satisfy every chunk including the remainder at the end
            if chunks
                .all(|chunk| Barcode::check_pattern_with_chunk_and_update(&chunk, &mut pattern))
                && Barcode::check_pattern_with_chunk_and_update(&chunks.remainder(), &mut pattern)
            {
                return length;
            }
        }

        self.0.len()
    }

    fn distinct_colors(&self) -> usize {
        self.0
            .iter()
            .filter_map(Option::as_ref)
            .collect::<HashSet<_>>()
            .len()
    }

    fn check_pattern_with_chunk_and_update(
        chunk: &[Option<Color>],
        pattern: &mut Vec<Option<Color>>,
    ) -> bool {
        let mut valid = true;

        for (idx, chunk_color) in chunk
            .iter()
            .enumerate()
            .filter_map(|(idx, color)| color.clone().map(|value| (idx, value)))
        {
            // pattern length should be equal or superior than the chunk's one
            let Some(pattern_color_ref) = pattern.get_mut(idx) else {
                return false;
            };

            match pattern_color_ref {
                Some(pattern_color) => {
                    if *pattern_color != chunk_color {
                        valid = false;
                        break;
                    }
                }
                None => *pattern_color_ref = Some(chunk_color),
            };
        }

        valid
    }
}

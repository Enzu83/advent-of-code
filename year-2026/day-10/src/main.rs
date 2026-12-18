use anyhow::{self, Context};

use std::{
    collections::{HashSet, VecDeque},
    fmt, fs,
    io::Read,
};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("example.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let regions = input
        .trim()
        .split("\n\n")
        .map(|r| Region::new(r))
        .collect::<Result<Vec<_>, _>>()?;

    regions.iter().for_each(|r| {
        r.grids.iter().for_each(|g| {
            print!("{}", g);
            println!();
        });
    });

    Ok(())
}

#[derive(Debug)]
struct Region {
    grids: Box<[Grid]>,
}

impl Region {
    fn new(s: &str) -> anyhow::Result<Self> {
        let (size, number) = Self::region_size_and_number(s)?;

        let mut sub_regions = vec![vec![]; number];

        s.lines().for_each(|l| {
            l.chars()
                .collect::<Vec<_>>()
                .chunks_exact(size)
                .enumerate()
                .for_each(|(n, r)| {
                    if let Some(v) = sub_regions.get_mut(n) {
                        v.extend_from_slice(r);
                        v.extend_from_slice(&['#', '\n']);
                    }
                })
        });

        let sub_regions = sub_regions
            .into_iter()
            .map(|v| v.into_iter().collect::<String>())
            .map(|r| Grid::new(&r))
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();

        Ok(Self { grids: sub_regions })
    }

    fn region_size_and_number(s: &str) -> anyhow::Result<(usize, usize)> {
        // get horizontal offset between 2 robots: robot 1 is at (1, 1).
        let mut robots = s
            .lines()
            .nth(1)
            .context("no second line")?
            .chars()
            .enumerate()
            .filter(|(_, ch)| *ch == '@');

        let robot_1_pos = robots.next().context("no robot 1")?.0;
        let robot_2_pos = robots.next().context("no robot 2")?.0;

        let size = robot_2_pos - robot_1_pos;
        let number = s.lines().next().unwrap().chars().count() / size;

        Ok((size, number))
    }

    fn get_instructions(&self) -> Option<Box<[Direction]>> {
        let Some((rows, cols)) = self.grids.iter().next().map(|g| (g.rows(), g.cols())) else {
            return None;
        };

        if rows < 2 || cols < 2 {
            return None;
        }

        let goal = (rows - 2, cols - 2);

        let mut sequence: VecDeque<_> = vec![vec![(1, 1); self.grids.len()]].into();

        let mut visited = HashSet::new();

        while let Some(robots) = sequence.back() {
            visited.insert(robots);

            if let Some(dir) = [Direction::LEFT, Direction::RIGHT, Direction::UP, Direction::DOWN].iter().find(|dir| {
                
            })
        }

        None
    }
}

#[derive(Debug)]
struct Grid {
    data: Box<[Tile]>,
    size: (usize, usize),
}

impl Grid {
    fn new(s: &str) -> anyhow::Result<Self> {
        let lines = s.lines();

        let rows = lines.clone().count();
        let cols = lines.clone().next().context("no lines")?.chars().count();

        let data = lines
            .flat_map(|l| l.chars().map(|ch| Tile::new(ch)))
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();

        Ok(Self {
            data,
            size: (rows, cols),
        })
    }

    fn rows(&self) -> usize {
        self.size.0
    }

    fn cols(&self) -> usize {
        self.size.1
    }

    fn to_index(&self, row: usize, col: usize) -> usize {
        row * self.size.1 + col
    }

    fn get(&self, row: usize, col: usize) -> Option<&Tile> {
        self.data.get(self.to_index(row, col))
    }

    fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut Tile> {
        self.data.get_mut(self.to_index(row, col))
    }

    fn set(&mut self, row: usize, col: usize, value: Tile) -> Option<&mut Tile> {
        let Some(v) = self.get_mut(row, col) else {
            return None;
        };
        *v = value;
        Some(v)
    }

    fn neighbors(&self, row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
        [(row - 1, col), (row, col - 1), (row + 1, col), (row, col + 1)].into_iter()
    }

}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.rows() {
            for col in 0..self.cols() {
                write!(f, "{}", self.get(row, col).unwrap())?;
            }
            write!(f, "\n")?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
enum Tile {
    EMPTY,
    CRYSTAL,
    ROBOT,
    SHELTER,
}

impl Default for Tile {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EMPTY => write!(f, "."),
            Self::CRYSTAL => write!(f, "#"),
            Self::ROBOT => write!(f, "@"),
            Self::SHELTER => write!(f, "S"),
        }
    }
}

impl Tile {
    fn new(ch: char) -> anyhow::Result<Self> {
        match ch {
            '.' => Ok(Self::EMPTY),
            '#' => Ok(Self::CRYSTAL),
            '@' => Ok(Self::ROBOT),
            'S' => Ok(Self::SHELTER),
            other => anyhow::bail!("cannot parse char {} as a Tile", other),
        }
    }
}

enum Direction {
    LEFT,
    RIGHT,
    UP,
    DOWN,
}

impl Direction {
    fn offset(&self, point: &) -> Option<(i32, i32)> {
        
    }
}

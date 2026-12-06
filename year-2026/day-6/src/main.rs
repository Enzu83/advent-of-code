use anyhow::{self, Context};

use std::{collections::HashMap, fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("example.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let square_grid = SquareGrid::try_from(input.as_str())?;

    println!("{:?}", square_grid);

    Ok(())
}

#[derive(Debug)]
struct LightConnections(HashMap<u32, Vec<u32>>);

impl LightConnections {
    fn parse_instruction(s: &str) -> anyhow::Result<(u32, Box<[u32]>)> {
        let (id, connections) = s.split_once("-").context("couldn't find '-'")?;

        let id = id.parse()?;
        let connections = connections
            .split(',')
            .map(|s| s.parse())
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();

        Ok((id, connections))
    }

    pub fn size(&self) -> usize {
        self.0.len().isqrt()
    }
}

impl TryFrom<&str> for LightConnections {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut map: HashMap<_, Vec<_>> = HashMap::new();

        let instructions = value
            .trim()
            .lines()
            .map(|s| LightConnections::parse_instruction(s))
            .collect::<Result<Vec<_>, _>>()?;

        for (id, connections) in instructions {
            connections.clone().into_iter().for_each(|c| {
                map.entry(c).and_modify(|e| e.push(id)).or_insert(vec![id]);
            });

            map.entry(id)
                .and_modify(|e| e.extend_from_slice(&connections))
                .or_insert(connections.clone().into_vec());
        }

        Ok(Self(map))
    }
}

impl TryInto<SquareGrid> for LightConnections {
    type Error = anyhow::Error;

    fn try_into(self) -> Result<SquareGrid, Self::Error> {
        let mut grid = SquareGrid::with_size(self.size());

        // find any corner (only 2 connections) and use it as the origin of the grid
        let corner = self
            .0
            .iter()
            .find_map(|(id, conn)| (conn.len() == 2).then(|| id))
            .context("couldn't find any light with only 2 connections")?;

        // start updating the grid from the corner
        grid.try_set(0, 0, *corner)?;

        // fill in the upper-left section grid
        for col in 0..self.size() {
            
        }

        Ok(grid)
    }
}

#[derive(Debug)]
struct SquareGrid {
    data: Box<[u32]>,
    size: usize,
}

impl SquareGrid {
    pub fn with_size(size: usize) -> Self {
        Self {
            data: vec![0; size * size].into_boxed_slice(),
            size,
        }
    }

    fn to_index(&self, row: usize, col: usize) -> usize {
        row * self.size + col
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&u32> {
        self.data.get(self.to_index(row, col))
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut u32> {
        self.data.get_mut(self.to_index(row, col))
    }

    pub fn try_set(&mut self, row: usize, col: usize, value: u32) -> anyhow::Result<()> {
        self.get_mut(row, col)
            .map(|v| *v = value)
            .context("couldn't set value in grid")
    }
}

impl TryFrom<&str> for SquareGrid {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        LightConnections::try_from(value)?.try_into()
    }
}

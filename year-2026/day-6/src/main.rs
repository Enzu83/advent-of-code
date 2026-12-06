use anyhow::{self, Context};

use std::{cmp::Ordering, collections::HashMap, fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let light_connections = LightConnections::try_from(input.as_str())?;

    let middle = light_connections.find_middle()?;

    println!("{}", middle);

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

impl LightConnections {
    // find the middle of the grid by going from a corner and moving along the diagonal
    fn find_middle(&self) -> anyhow::Result<&u32> {
        // find any corner (only 2 connections) and get its 2 neighbors
        let Some((mut corner, (mut neighbor_1, mut neighbor_2))) = self
            .0
            .iter()
            .find_map(|(id, conn)| (conn.len() == 2).then(|| (id, (&conn[0], &conn[1]))))
        else {
            anyhow::bail!("couldn't find any light with only 2 connections")
        };

        // move along the diagonal by getting the common neighbor between the 2 neighbors
        // this will be the new corner and the new 2 neighbors will be the other 2 neighbors
        // of the new corner
        for _ in 0..(self.size() - 1) / 2 {
            let neighbor_1_connections = self.0.get(neighbor_1).context("couldn't get neighbor 1 connections")?;
            let neighbor_2_connections = self.0.get(neighbor_2).context("couldn't get neighbor 2 connections")?;

            corner = neighbor_1_connections
                .iter()
                .filter(|conn| neighbor_2_connections.contains(*conn) && *conn != corner)
                .next()
                .context("couldn't get common neighbor")?;

            let mut new_neighbors = self
                .0
                .get(corner)
                .context("couldn't get new corner connections")?
                .iter()
                .filter(|conn| **conn != *neighbor_1 && **conn != *neighbor_2);
            
            neighbor_1 = new_neighbors.next().context("couldn't get new neighbor 1")?;
            neighbor_2 = new_neighbors.next().context("couldn't get new neighbor 2")?;
        }

        Ok(corner)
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

    pub fn get_diagonal_points(&mut self, diag_idx: usize) -> Option<Vec<(usize, usize)>> {
        if diag_idx > 2 * self.size {
            return None;
        }

        Some(match diag_idx.cmp(&(self.size - 1)) {
            // lower diag
            Ordering::Greater => (0..(2 * self.size - diag_idx - 1))
                .map(|k| (self.size - 1 - k, k + (diag_idx - self.size + 1)))
                .collect(),
            // upper diag + main diag
            _ => (0..diag_idx + 1).map(|k| (diag_idx - k, k)).collect(),
        })
    }
}

use anyhow::{self, Context};

use std::{cmp::Ordering, collections::HashMap, fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let light_connections = LightConnections::try_from(input.as_str())?;

    println!("Middle of the grid: {}", light_connections.find_middle()?);

    let grid: SquareGrid = SquareGrid::try_with_connections(&light_connections)?;

    let (flipped, rotation, shift) = grid.find_transformation(&(47,30), &(29, 59), &(56, 35)).unwrap();
    
    for row in 0..grid.size() {
        for col in 0..grid.size() {
            if let Some(light) = grid.get(row, col) && *light == 2026 {
                let mut pos = (row.try_into().unwrap(), col.try_into().unwrap());

                if flipped {
                    flip(&mut pos);
                }

                rotate(&mut pos, rotation);
                
                println!("Light {} after transformation: {:?}", light, (pos.0 + shift.0, pos.1 + shift.1));
            }
        }
    }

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
        let (mut corner, (mut neighbor_1, mut neighbor_2)) = self
            .find_corner()
            .context("couldn't find any light with only 2 connections")?;

        // move along the diagonal by getting the common neighbor between the 2 neighbors
        // this will be the new corner and the new 2 neighbors will be the other 2 neighbors
        // of the new corner
        for _ in 0..(self.size() - 1) / 2 {
            let neighbor_1_connections = self
                .0
                .get(neighbor_1)
                .context("couldn't get neighbor 1 connections")?;
            let neighbor_2_connections = self
                .0
                .get(neighbor_2)
                .context("couldn't get neighbor 2 connections")?;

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

            neighbor_1 = new_neighbors
                .next()
                .context("couldn't get new neighbor 1")?;
            neighbor_2 = new_neighbors
                .next()
                .context("couldn't get new neighbor 2")?;
        }

        Ok(corner)
    }

    fn find_corner(&self) -> Option<(&u32, (&u32, &u32))> {
        self.0
            .iter()
            .find_map(|(id, conn)| (conn.len() == 2).then(|| (id, (&conn[0], &conn[1]))))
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

    pub fn size(&self) -> usize {
        self.size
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
        if diag_idx >= 2 * self.size - 1 {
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

    pub fn try_with_connections(light_connections: &LightConnections) -> anyhow::Result<Self> {
        let mut grid = SquareGrid::with_size(light_connections.size());

        let (corner, (neighbor_1, neighbor_2)) = light_connections
            .find_corner()
            .context("couldn't find any light with only 2 connections")?;

        grid.try_set(0, 0, *corner)?;
        grid.try_set(1, 0, *neighbor_1)?;
        grid.try_set(0, 1, *neighbor_2)?;

        for k in 1..(2 * light_connections.size() - 1) {
            let diagonal_points = grid
                .get_diagonal_points(k)
                .context("couldn't get diagonal")?;
            // find the light to put at the right of the point
            for point in diagonal_points.iter() {
                // already at the right edge, no need to
                if point.1 == light_connections.size()-1 {
                    continue;
                }

                // at the top, get the right light by taking the last connection
                if point.0 == 0 && point.1 > 0 {
                    let light_left = grid.get(point.0, point.1 - 1).unwrap();
                    let light_below = grid.get(point.0 + 1, point.1).unwrap();
                    let light_right = light_connections.0.get(grid.get(point.0, point.1).unwrap())
                        .unwrap()
                        .iter()
                        .filter(|conn| *conn != light_left && *conn != light_below)
                        .next()
                        .unwrap();

                    grid.try_set(point.0, point.1 + 1, *light_right)?;
                    continue;
                }

                // find the right light by taking the common connection with the diagonal point above
                let diagonal_point_above_connections = light_connections.0.get(grid.get(point.0 - 1, point.1 + 1).unwrap()).unwrap();
                let connections = light_connections.0.get(grid.get(point.0, point.1).unwrap()).unwrap();

                let light_above = grid.get(point.0 - 1, point.1).unwrap();
                let light_right = connections.iter().filter(|conn| diagonal_point_above_connections.contains(&conn) && *conn != light_above).next().unwrap();
                grid.try_set(point.0, point.1 + 1, *light_right)?;

                // at the left edge, find the light below by taking the last connection not already in the grid
                if point.1 == 0 && point.0 < light_connections.size()-1 {
                    let light_above = grid.get(point.0 - 1, point.1).unwrap();
                    let light_right = grid.get(point.0, point.1 + 1).unwrap();

                    let light_below = light_connections
                        .0
                        .get(grid.get(point.0, point.1).unwrap())
                        .unwrap()
                        .iter()
                        .filter(|conn| *conn != light_above && *conn != light_right)
                        .next()
                        .unwrap();

                    grid.try_set(point.0 + 1, point.1, *light_below)?;
                }
            }

            // find the light below
        }

        Ok(grid)
    }

    // try every flip and rotation to adjust the 2 vectors (A1,A3) + (A2,A3) with the vector (v1, v2) given by the problem 
    pub fn find_transformation(&self, one: &(i32, i32), two: &(i32, i32), three: &(i32, i32)) -> Option<(bool, u32, (i32, i32))> {
        let v1 = (two.0 - one.0, two.1 - one.1);
        let v2 = (three.0 - one.0, three.1 - one.1);

        let mut one_pos = (0, 0);
        let mut two_pos = (0, 0);
        let mut three_pos = (0, 0);

        for row in 0..self.size {
            for col in 0..self.size {
                let pos = (row.try_into().unwrap(), col.try_into().unwrap());
                match self.get(row, col).unwrap() {
                    1 => one_pos = pos,
                    2 => two_pos = pos,
                    3 => three_pos = pos,
                    _ => {},
                }
            }
        }
        
        for rotation in [0, 90, 180, 270] {
            for flipped in [false, true] {
                let mut new_one_pos = one_pos.clone();
                let mut new_two_pos = two_pos.clone();
                let mut new_three_pos = three_pos.clone();

                if flipped {
                    flip(&mut new_one_pos);
                    flip(&mut new_two_pos);
                    flip(&mut new_three_pos);
                }
                
                rotate(&mut new_one_pos, rotation);
                rotate(&mut new_two_pos, rotation);
                rotate(&mut new_three_pos, rotation);

                let new_v1 = (new_two_pos.0 - new_one_pos.0, new_two_pos.1 - new_one_pos.1);
                let new_v2 = (new_three_pos.0 - new_one_pos.0, new_three_pos.1 - new_one_pos.1);

                if new_v1 == v1 && new_v2 == v2 {
                    return Some((flipped, rotation, (one.0 - new_one_pos.0, one.1 - new_one_pos.1)))
                }
            }
        }

        None
    }
}

fn flip(point: &mut (i32, i32)) {
    point.0 *= -1;
}

fn rotate(point: &mut (i32, i32), rotation: u32) {
    match rotation {
        90 => {
            let old_x = point.0;
            point.0 = point.1;
            point.1 = -old_x;
        },
        180 => {
            point.0 *= -1;
            point.1 *= -1;
        },
        270 => {
            let old_x = point.0;
            point.0 = -point.1;
            point.1 = old_x;
        },
        _ => {},
    }
}
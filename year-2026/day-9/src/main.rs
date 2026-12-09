use anyhow::{self, Context};

use std::{fmt, fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let mut mainboard = Mainboard::new(&input)?;

    println!("{}", mainboard);

    mainboard.resolve_grid();

    println!("{}", mainboard);

    println!("Time to print resolved grid: {}", mainboard.time_to_print());

    mainboard.resolve_circuit();
    
    Ok(())
}

struct Mainboard {
    grid: Grid,
}

impl Mainboard {
    fn new(s: &str) -> anyhow::Result<Self> {
        let lines = s.trim().lines();

        let rows = lines.clone().count();
        let cols = lines
            .clone()
            .next()
            .context("no lines found in string")?
            .len();

        let mut grid = Grid::new(rows, cols);

        for (row, line) in s.trim().lines().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let tile = Tile::parse(ch)?;
                grid.set(row, col, tile)?;
            }
        }

        Ok(Self { grid })
    }

    fn resolve_grid(&mut self) {
        // iterate multiple times to resolve tile that depends on later tiles to be resolved
        // Optimisation: Could be removed by iterating correctly on the grid (from corners to center)
        for _ in 0..self.grid.rows() {
            for (row, col) in self.grid.tiles().collect::<Vec<_>>() {
                if self.grid.get(row, col).is_some_and(|tile| tile.is_empty()) {
                    self.grid.compute_tile(row, col).unwrap();
                }
            }
        }
    }

    fn resolve_circuit(&mut self) {
        todo!()
    }

    fn time_to_print(&self) -> u64 {
        self.grid
            .tiles()
            .filter_map(|(row, col)| {
                self.grid
                    .get(row, col)
                    .and_then(|tile| Some(tile.base_price() * Mainboard::print_factor(row, col)))
            })
            .sum()
    }

    fn print_factor(row: usize, col: usize) -> u64 {
        1 + (row as u64) + (col as u64) * 1000
    }
}

impl fmt::Display for Mainboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.grid.rows() {
            for col in 0..self.grid.cols() {
                match self.grid.get(row, col) {
                    Some(tile) => write!(f, "{}", tile)?,
                    None => write!(f, "?")?,
                }
            }
            write!(f, "\n")?;
        }

        Ok(())
    }
}

struct Grid {
    data: Box<[Tile]>,
    size: (usize, usize),
}

impl Grid {
    fn new(rows: usize, cols: usize) -> Self {
        Self {
            data: vec![Tile::default(); rows * cols].into_boxed_slice(),
            size: (rows, cols),
        }
    }

    fn rows(&self) -> usize {
        self.size.0
    }

    fn cols(&self) -> usize {
        self.size.1
    }

    fn tiles(&self) -> impl Iterator<Item = (usize, usize)> {
        (0..self.rows()).flat_map(move |row| (0..self.cols()).map(move |col| (row, col)))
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

    fn set(&mut self, row: usize, col: usize, value: Tile) -> anyhow::Result<()> {
        let Some(v) = self.get_mut(row, col) else {
            anyhow::bail!(
                "couldn't get value referencce at ({}, {}), grid size is {:?}",
                row,
                col,
                self.size
            )
        };

        Ok(*v = value)
    }

    fn compute_tile(&mut self, row: usize, col: usize) -> anyhow::Result<()> {
        if let Some(tile) = Neighbors::get(&self, row, col).compute_tile() {
            return self.set(row, col, tile);
        }

        Ok(())
    }

    fn get_neighbor(&self, row: usize, col: usize, neighbor: Direction) -> Option<&Tile> {
        match neighbor {
            Direction::RIGHT => (col + 1 < self.cols())
                .then(|| self.get(row, col + 1))
                .unwrap_or(None),
            Direction::LEFT => (col > 0).then(|| self.get(row, col - 1)).unwrap_or(None),
            Direction::TOP => (row > 0).then(|| self.get(row - 1, col)).unwrap_or(None),
            Direction::BOTTOM => (row + 1 < self.rows())
                .then(|| self.get(row + 1, col))
                .unwrap_or(None),
        }
    }
}

#[derive(Clone)]
enum Tile {
    EMPTY,
    WALL,
    HORIZONTAL,
    VERTICAL,
    TOPRIGHT,
    TOPLEFT,
    BOTTOMRIGHT,
    BOTTOMLEFT,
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
            Self::WALL => write!(f, "#"),
            Self::HORIZONTAL => write!(f, "-"),
            Self::VERTICAL => write!(f, "|"),
            Self::BOTTOMRIGHT => write!(f, "F"),
            Self::BOTTOMLEFT => write!(f, "7"),
            Self::TOPRIGHT => write!(f, "L"),
            Self::TOPLEFT => write!(f, "J"),
        }
    }
}

impl Tile {
    fn parse(ch: char) -> anyhow::Result<Self> {
        match ch {
            '.' => Ok(Self::EMPTY),
            '#' => Ok(Self::WALL),
            '-' => Ok(Self::HORIZONTAL),
            '|' => Ok(Self::VERTICAL),
            'F' => Ok(Self::BOTTOMRIGHT),
            '7' => Ok(Self::BOTTOMLEFT),
            'L' => Ok(Self::TOPRIGHT),
            'J' => Ok(Self::TOPLEFT),
            other => anyhow::bail!("unexpected char {} to parse for Tile", other),
        }
    }

    fn connectable_to(&self, direction: Direction) -> bool {
        match self {
            Self::HORIZONTAL => matches!(direction, Direction::RIGHT | Direction::LEFT),
            Self::VERTICAL => matches!(direction, Direction::BOTTOM | Direction::TOP),
            Self::BOTTOMRIGHT => matches!(direction, Direction::TOP | Direction::LEFT),
            Self::BOTTOMLEFT => matches!(direction, Direction::TOP | Direction::RIGHT),
            Self::TOPRIGHT => matches!(direction, Direction::BOTTOM | Direction::LEFT),
            Self::TOPLEFT => matches!(direction, Direction::BOTTOM | Direction::RIGHT),
            Self::EMPTY | Self::WALL => false,
        }
    }

    fn is_empty(&self) -> bool {
        matches!(self, Tile::EMPTY)
    }

    fn base_price(&self) -> u64 {
        match self {
            Self::VERTICAL => 2,
            Self::HORIZONTAL => 3,
            Self::BOTTOMRIGHT => 5,
            Self::BOTTOMLEFT => 7,
            Self::TOPRIGHT => 11,
            Self::TOPLEFT => 13,
            _ => 0,
        }
    }
}

struct Neighbors<'a> {
    right: Option<&'a Tile>,
    left: Option<&'a Tile>,
    top: Option<&'a Tile>,
    bottom: Option<&'a Tile>,
}

impl<'a> Neighbors<'a> {
    fn get(grid: &'a Grid, row: usize, col: usize) -> Self {
        Self {
            right: grid.get_neighbor(row, col, Direction::RIGHT),
            left: grid.get_neighbor(row, col, Direction::LEFT),
            top: grid.get_neighbor(row, col, Direction::TOP),
            bottom: grid.get_neighbor(row, col, Direction::BOTTOM),
        }
    }

    fn compute_tile(self) -> Option<Tile> {
        // case 1: both ends can be connected (ie. tiles)

        // horizontal
        if self.connectable(Direction::RIGHT) && self.connectable(Direction::LEFT) {
            return Some(Tile::HORIZONTAL);
        }

        // vertical
        if self.connectable(Direction::BOTTOM) && self.connectable(Direction::TOP) {
            return Some(Tile::VERTICAL);
        }

        // bottom right
        if self.connectable(Direction::BOTTOM) && self.connectable(Direction::RIGHT) {
            return Some(Tile::BOTTOMRIGHT);
        }

        // bottom left
        if self.connectable(Direction::BOTTOM) && self.connectable(Direction::LEFT) {
            return Some(Tile::BOTTOMLEFT);
        }

        // top right
        if self.connectable(Direction::TOP) && self.connectable(Direction::RIGHT) {
            return Some(Tile::TOPRIGHT);
        }

        // top left
        if self.connectable(Direction::TOP) && self.connectable(Direction::LEFT) {
            return Some(Tile::TOPLEFT);
        }

        // case 2: both ends are not connectable (ie. tile that can't be connected)
        // then it can only be the tile that connects the other two directions

        // horizontal
        if self.not_connectable(Direction::RIGHT) && self.not_connectable(Direction::LEFT) {
            return Some(Tile::VERTICAL);
        }

        // vertical
        if self.not_connectable(Direction::BOTTOM) && self.not_connectable(Direction::TOP) {
            return Some(Tile::HORIZONTAL);
        }

        // bottom right
        if self.not_connectable(Direction::BOTTOM) && self.not_connectable(Direction::RIGHT) {
            return Some(Tile::TOPLEFT);
        }

        // bottom left
        if self.not_connectable(Direction::BOTTOM) && self.not_connectable(Direction::LEFT) {
            return Some(Tile::TOPRIGHT);
        }

        // top right
        if self.not_connectable(Direction::TOP) && self.not_connectable(Direction::RIGHT) {
            return Some(Tile::BOTTOMLEFT);
        }

        // top left
        if self.not_connectable(Direction::TOP) && self.not_connectable(Direction::LEFT) {
            return Some(Tile::BOTTOMRIGHT);
        }

        // case 3: at least of the ends is empty
        // there should be not other accesible tile to resolve the tile

        // horizontal
        if self.accesible(Direction::RIGHT)
            && self.accesible(Direction::LEFT)
            && !self.accesible(Direction::BOTTOM)
            && !self.accesible(Direction::TOP)
        {
            return Some(Tile::HORIZONTAL);
        }

        // vertical
        if self.accesible(Direction::BOTTOM)
            && self.accesible(Direction::TOP)
            && !self.accesible(Direction::RIGHT)
            && !self.accesible(Direction::LEFT)
        {
            return Some(Tile::VERTICAL);
        }

        // bottom right
        if self.accesible(Direction::BOTTOM)
            && self.accesible(Direction::RIGHT)
            && !self.accesible(Direction::TOP)
            && !self.accesible(Direction::LEFT)
        {
            return Some(Tile::BOTTOMRIGHT);
        }

        // bottom left
        if self.accesible(Direction::BOTTOM)
            && self.accesible(Direction::LEFT)
            && !self.accesible(Direction::TOP)
            && !self.accesible(Direction::RIGHT)
        {
            return Some(Tile::BOTTOMLEFT);
        }

        // top right
        if self.accesible(Direction::TOP)
            && self.accesible(Direction::RIGHT)
            && !self.accesible(Direction::BOTTOM)
            && !self.accesible(Direction::LEFT)
        {
            return Some(Tile::TOPRIGHT);
        }

        // top left
        if self.accesible(Direction::TOP)
            && self.accesible(Direction::LEFT)
            && !self.accesible(Direction::BOTTOM)
            && !self.accesible(Direction::RIGHT)
        {
            return Some(Tile::TOPLEFT);
        }

        None
    }

    // check if there's a tile that can be connected
    fn connectable(&self, direction: Direction) -> bool {
        self.direction_to_tile(direction)
            .is_some_and(|tile| tile.connectable_to(direction))
    }

    // check if there's a tile and if it cannot be connected
    fn not_connectable(&self, direction: Direction) -> bool {
        let Some(tile) = self.direction_to_tile(direction) else {
            return false;
        };

        match tile {
            Tile::EMPTY => false,
            other => !other.connectable_to(direction),
        }
    }

    // check if there's a empty tile
    fn free(&self, direction: Direction) -> bool {
        self.direction_to_tile(direction)
            .is_some_and(|tile| tile.is_empty())
    }

    // check if there's a tile that can be connected or an empty tile
    fn accesible(&self, direction: Direction) -> bool {
        self.connectable(direction) || self.free(direction)
    }

    fn direction_to_tile(&'a self, direction: Direction) -> &'a Option<&'a Tile> {
        match direction {
            Direction::RIGHT => &self.right,
            Direction::LEFT => &self.left,
            Direction::BOTTOM => &self.bottom,
            Direction::TOP => &self.top,
        }
    }
}

#[derive(Clone, Copy)]
enum Direction {
    RIGHT,
    LEFT,
    TOP,
    BOTTOM,
}

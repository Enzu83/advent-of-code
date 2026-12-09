use anyhow::{self, Context};

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt, fs,
    io::Read,
};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("example.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let mut mainboard = Mainboard::new(&input)?;

    println!("{}", mainboard);

    mainboard.resolve_grid();

    println!("{}", mainboard);

    println!("Time to print resolved grid: {}", mainboard.time_to_print());

    mainboard.resolve_circuit();

    println!("{}", mainboard);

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
                grid.set(row, col, tile);
            }
        }

        Ok(Self { grid })
    }

    fn resolve_grid(&mut self) {
        // iterate as many times as there's rows to resolve tiles that depends on later tiles to be resolved
        // Optimisation: Could be removed by iterating correctly on the grid (from corners to center)
        for _ in 0..self.grid.rows() {
            for (row, col) in self.grid.tiles().collect::<Vec<_>>() {
                if self.grid.get(row, col).is_some_and(|tile| tile.is_empty()) {
                    self.grid.resolve_tile(row, col);
                }
            }
        }
    }

    fn resolve_circuit(&mut self) {
        // start from the top-left corner
        let start = (0, 0);
        let tile = self.grid.get(start.0, start.1).cloned().unwrap();
        let mut path = VecDeque::from([(start, tile)]);

        // put what has been tried, some are removed when the path is reverted
        let mut visited = HashSet::new();

        let number_of_tiles = self.grid.rows() * self.grid.cols();

        // iterate until the path has tiles and doesn't contain all the tiles
        while path.iter().len() < number_of_tiles
            && let Some(((row, col), tile)) = path.back().cloned()
        {
            println!("({}, {}), {}", row, col, tile);
            // insert (pos, tile) in explored tiles
            visited.insert((row, col, tile.clone()));

            //println!("{:?}", visited);
            // get the next tile by getting all the remaining compatible neighbors
            // conditions: neighbor exists, its tile isn't explored yet and can be connected with the current tile
            let neighbors: Vec<_> = DIRECTIONS
                .into_iter()
                // neighbor exists
                .filter_map(|dir| {
                    self.grid
                        .get_neighbor_position(row, col, dir)
                        .and_then(|(r, c)| Some((r, c, dir)))
                })
                .filter_map(|(r, c, dir)| self.grid.get(r, c).and_then(|t| Some((r, c, dir, t))))
                .filter_map(|(r, c, dir, t)| {
                    tile.can_be_connected_with(t, dir)
                        .then(|| ((r, c), dir, t.clone()))
                })
                .filter(|((r, c), _, t)| !visited.contains(&(*r, *c, t.clone())))
                .collect();

            println!("{:?}", neighbors);
            println!();

            // check if a neighbor is an already resolved tile. if so, take this path
            if let Some(((next_row, next_col), _, next_tile)) =
                neighbors.iter().find(|(_, _, t)| !t.is_empty()).cloned()
            {
                path.push_back(((next_row, next_col), next_tile));
                continue;
            }

            // unresolved tile case (ie. empty tile)
            let Some(((next_row, next_col), dir, original_next_tile)) =
                neighbors.into_iter().next()
            else {
                // couldn't progress more in the path: reverting the last tile in the path
                path.pop_back();
                continue;
            };

            for next_tile in CONNECTABLE_TILE {
                if tile.can_be_connected_with(&next_tile, dir) {
                    visited.insert((next_row, next_col, original_next_tile.clone()));
                    path.push_back(((next_row, next_col), next_tile.clone()));
                }
            }
        }

        let mut v: Vec<_> = visited.iter().collect();
        v.sort_by(|(r1, c1, _), (r2, c2, _)| (*r1, *c1).cmp(&(*r2, *c2)));
        println!("{:?}", v);
        println!("{:?}", path);

        for ((row, col), tile) in path {
            self.grid.set(row, col, tile);
        }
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

    fn set(&mut self, row: usize, col: usize, value: Tile) -> Option<&Tile> {
        let Some(v) = self.get_mut(row, col) else {
            return None;
        };

        *v = value;
        Some(v)
    }

    // Return the reference to the tile if one was inserted
    fn resolve_tile(&mut self, row: usize, col: usize) -> Option<&Tile> {
        let Some(tile) = Neighbors::get(&self, row, col).resolve_tile() else {
            return None;
        };

        self.set(row, col, tile)
    }

    fn get_neighbor(&self, row: usize, col: usize, direction: Direction) -> Option<&Tile> {
        let Some((row, col)) = self.get_neighbor_position(row, col, direction) else {
            return None;
        };

        self.get(row, col)
    }

    fn get_neighbor_position(
        &self,
        row: usize,
        col: usize,
        direction: Direction,
    ) -> Option<(usize, usize)> {
        match direction {
            Direction::RIGHT => (col + 1 < self.cols())
                .then(|| Some((row, col + 1)))
                .unwrap_or(None),
            Direction::LEFT => (col > 0).then(|| Some((row, col - 1))).unwrap_or(None),
            Direction::TOP => (row > 0).then(|| Some((row - 1, col))).unwrap_or(None),
            Direction::BOTTOM => (row + 1 < self.rows())
                .then(|| Some((row + 1, col)))
                .unwrap_or(None),
        }
    }

    fn get_possible_tiles(&self) -> HashMap<(usize, usize), HashSet<Tile>> {
        let mut map = HashMap::new();

        for (row, col) in self.tiles() {
            if let Some(possible_tiles) = self.get_possible_tiles_for(row, col)
                && !possible_tiles.is_empty()
            {
                map.insert((row, col), possible_tiles);
            }
        }

        map
    }

    fn get_possible_tiles_for(&self, row: usize, col: usize) -> Option<HashSet<Tile>> {
        if self.get(row, col).is_some_and(|tile| !tile.is_empty()) {
            return None;
        }

        Some(Neighbors::get(self, row, col).get_possible_tiles())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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

const CONNECTABLE_TILE: [Tile; 6] = [
    Tile::HORIZONTAL,
    Tile::VERTICAL,
    Tile::BOTTOMRIGHT,
    Tile::BOTTOMLEFT,
    Tile::TOPRIGHT,
    Tile::TOPLEFT,
];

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

    fn can_be_connected_with(&self, other: &Self, dir: Direction) -> bool {
        match self {
            Self::HORIZONTAL => match dir {
                Direction::LEFT => other.match_dir(Direction::LEFT),
                Direction::RIGHT => other.match_dir(Direction::RIGHT),
                _ => false,
            },
            Self::VERTICAL => match dir {
                Direction::BOTTOM => other.match_dir(Direction::BOTTOM),
                Direction::TOP => other.match_dir(Direction::TOP),
                _ => false,
            },
            Self::BOTTOMLEFT => match dir {
                Direction::BOTTOM => other.match_dir(Direction::BOTTOM),
                Direction::LEFT => other.match_dir(Direction::LEFT),
                _ => false,
            },
            Self::BOTTOMRIGHT => match dir {
                Direction::BOTTOM => other.match_dir(Direction::BOTTOM),
                Direction::RIGHT => other.match_dir(Direction::RIGHT),
                _ => false,
            },
            Self::TOPLEFT => match dir {
                Direction::TOP => other.match_dir(Direction::TOP),
                Direction::LEFT => other.match_dir(Direction::LEFT),
                _ => false,
            },
            Self::TOPRIGHT => match dir {
                Direction::TOP => other.match_dir(Direction::TOP),
                Direction::RIGHT => other.match_dir(Direction::RIGHT),
                _ => false,
            },
            _ => false,
        }
    }

    fn match_dir(&self, direction: Direction) -> bool {
        if matches!(self, Self::EMPTY) {
            return true;
        }

        match direction {
            Direction::RIGHT => matches!(self, Self::HORIZONTAL | Self::BOTTOMLEFT | Self::TOPLEFT),
            Direction::LEFT => {
                matches!(self, Self::HORIZONTAL | Self::BOTTOMRIGHT | Self::TOPRIGHT)
            }
            Direction::BOTTOM => matches!(self, Self::VERTICAL | Self::TOPLEFT | Self::TOPRIGHT),
            Direction::TOP => matches!(self, Self::VERTICAL | Self::BOTTOMLEFT | Self::BOTTOMRIGHT),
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

    // return the only possible tile based on its neighbor
    // if there's no candidates or multiple ones, None is returned
    fn resolve_tile(&self) -> Option<Tile> {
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

        // case 2: at least of the ends is empty
        // there should be no other accesible tile to resolve the tile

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

    // get all tiles that respect the connections of the neighbors
    // empty tiles are treated as possible connections
    fn get_possible_tiles(&self) -> HashSet<Tile> {
        let mut possible_tiles = HashSet::new();

        // horizontal
        if self.accesible(Direction::RIGHT)
            && self.accesible(Direction::LEFT)
            && !self.connectable(Direction::BOTTOM)
            && !self.connectable(Direction::TOP)
        {
            possible_tiles.insert(Tile::HORIZONTAL);
        }

        // vertical
        if self.accesible(Direction::BOTTOM)
            && self.accesible(Direction::TOP)
            && !self.connectable(Direction::RIGHT)
            && !self.connectable(Direction::LEFT)
        {
            possible_tiles.insert(Tile::VERTICAL);
        }

        // bottom right
        if self.accesible(Direction::BOTTOM)
            && self.accesible(Direction::RIGHT)
            && !self.connectable(Direction::TOP)
            && !self.connectable(Direction::LEFT)
        {
            possible_tiles.insert(Tile::BOTTOMRIGHT);
        }

        // bottom left
        if self.accesible(Direction::BOTTOM)
            && self.accesible(Direction::LEFT)
            && !self.connectable(Direction::TOP)
            && !self.connectable(Direction::RIGHT)
        {
            possible_tiles.insert(Tile::BOTTOMLEFT);
        }

        // top right
        if self.accesible(Direction::TOP)
            && self.accesible(Direction::RIGHT)
            && !self.connectable(Direction::BOTTOM)
            && !self.connectable(Direction::LEFT)
        {
            possible_tiles.insert(Tile::TOPRIGHT);
        }

        // top left
        if self.accesible(Direction::TOP)
            && self.accesible(Direction::LEFT)
            && !self.connectable(Direction::BOTTOM)
            && !self.connectable(Direction::RIGHT)
        {
            possible_tiles.insert(Tile::TOPLEFT);
        }

        possible_tiles
    }

    // check if there's a tile that can be connected
    fn connectable(&self, direction: Direction) -> bool {
        self.direction_to_tile(direction)
            .is_some_and(|tile| tile.connectable_to(direction))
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

    fn direction_to_tile(&self, direction: Direction) -> &Option<&Tile> {
        match direction {
            Direction::RIGHT => &self.right,
            Direction::LEFT => &self.left,
            Direction::BOTTOM => &self.bottom,
            Direction::TOP => &self.top,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    RIGHT,
    LEFT,
    TOP,
    BOTTOM,
}

const DIRECTIONS: [Direction; 4] = [
    Direction::RIGHT,
    Direction::LEFT,
    Direction::BOTTOM,
    Direction::TOP,
];

use anyhow::{self, Context};

use std::{
    collections::{HashMap, HashSet},
    fmt,
    fs::{self, File},
    io::{Read, Write},
};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let mut locations = Locations::new(&input)?;

    println!(
        "Location of 'SHOVEL': {:?}",
        locations.resolve_for("SHOVEL")
    );

    for k in 0..10 {
        locations.resolve_all();
    }

    println!("Location of 'X': {:?}", locations.resolve_for("X"));

    println!(
        "{:?}, {:?}",
        locations.coordinates.get("HMVMM"),
        locations.coordinates.get("FBMBQH")
    );

    let mut points = locations
        .coordinates
        .clone()
        .into_iter()
        .collect::<Vec<_>>();

    points.sort_by(|(_, point_1), (_, point_2)| point_1.cmp(&point_2));

    for (_, point) in points {
        if let Some(point) = point {
            //println!("{}", point)
        }
    }

    let mut file = File::create("output.txt")?;
    for (_, point) in locations.coordinates.iter() {
        if let Some(point) = point {
            file.write(format!("{}\n", point).as_bytes())?;
        }
    }

    let mut file = File::create("raw.txt")?;
    for (label, point) in locations.coordinates.iter() {
        if let Some(point) = point {
            file.write(format!("{}: {}\n", label, point).as_bytes())?;
        }
    }

    file.flush()?;

    let mut locations = Locations::new_exhaustive(&input)?;

    for k in 0..locations.coordinates.len() {
        println!("{k}");
        locations.resolve_all();
    }

    let mut file = File::create("new_raw.txt")?;
    for (label, point) in locations.coordinates.iter() {
        if let Some(point) = point {
            file.write(format!("{}: {}\n", label, point).as_bytes())?;
        }
    }
    file.flush()?;

    let mut file = File::create("new_output.txt")?;
    for (_, point) in locations.coordinates.iter() {
        if let Some(point) = point {
            file.write(format!("{}\n", point).as_bytes())?;
        }
    }
    file.flush()?;

    println!("New Location of X: {:?}", locations.coordinates.get("X"));

    Ok(())
}

#[derive(Debug)]
struct Locations<'a> {
    coordinates: HashMap<&'a str, Option<Point>>,
    instructions: HashMap<&'a str, Vec<Instruction<'a>>>,
}

impl<'a, 'b: 'a> Locations<'a> {
    fn new(s: &'b str) -> anyhow::Result<Self> {
        let mut coordinates = HashMap::new();
        let mut instructions = HashMap::new();

        for line in s.trim().lines() {
            let (label, entry) = Entry::parse(line)?;

            match entry {
                Entry::LITERAL(point) => {
                    coordinates.insert(label, Some(point));
                }
                Entry::RELATION(instruction) => {
                    coordinates.entry(label).or_insert(None);

                    match instruction.clone() {
                        Instruction::BETWEEN(first, second) => {
                            coordinates.entry(first).or_insert(None);
                            coordinates.entry(second).or_insert(None);
                        }
                        Instruction::FROM(from, _) => {
                            coordinates.entry(from).or_insert(None);
                        }
                        _ => {}
                    };

                    instructions
                        .entry(label)
                        .and_modify(|v: &mut Vec<Instruction<'_>>| v.push(instruction.clone()))
                        .or_insert(vec![instruction.clone()]);
                }
            }
        }

        Ok(Self {
            coordinates,
            instructions,
        })
    }

    // include all relations in all labels list
    fn new_exhaustive(s: &'b str) -> anyhow::Result<Self> {
        let mut coordinates = HashMap::new();
        let mut instructions = HashMap::new();

        for line in s.trim().lines() {
            let (label, entry) = Entry::parse(line)?;

            match entry {
                Entry::LITERAL(point) => {
                    coordinates.insert(label, Some(point));
                }
                Entry::RELATION(instruction) => {
                    coordinates.entry(label).or_insert(None);

                    let additional_instructions = match instruction.clone() {
                        Instruction::BETWEEN(first, second) => {
                            coordinates.entry(first).or_insert(None);
                            coordinates.entry(second).or_insert(None);

                            vec![
                                (second, Instruction::MIDDLE(label, first)),
                                (first, Instruction::MIDDLE(label, second)),
                            ]
                        }
                        Instruction::FROM(from, shift) => {
                            coordinates.entry(from).or_insert(None);
                            vec![(from, Instruction::FROM(label, shift.opposite()))]
                        }
                        _ => Vec::new(),
                    };

                    instructions
                        .entry(label)
                        .and_modify(|v: &mut Vec<Instruction<'_>>| v.push(instruction.clone()))
                        .or_insert(vec![instruction.clone()]);

                    for (label, instruction) in additional_instructions {
                        instructions
                            .entry(label)
                            .and_modify(|v: &mut Vec<Instruction<'_>>| v.push(instruction.clone()))
                            .or_insert(vec![instruction.clone()]);
                    }
                }
            }
        }

        Ok(Self {
            coordinates,
            instructions,
        })
    }

    fn resolve_for(&mut self, label: &str) -> Option<Point> {
        if let Some(Some(point)) = self.coordinates.get(label) {
            return Some(point.clone());
        }

        let Some(instructions) = self.instructions.get(label).cloned() else {
            return None;
        };

        for relation in instructions {
            match relation {
                Instruction::BETWEEN(first_label, second_label) => {
                    let first_point = self.resolve_for(first_label);
                    let second_point = self.resolve_for(second_label);

                    if let Some(first_point) = first_point.as_ref() {
                        self.coordinates
                            .entry(first_label)
                            .or_insert(Some(first_point.clone()));
                    }

                    if let Some(second_point) = second_point.as_ref() {
                        self.coordinates
                            .entry(second_label)
                            .or_insert(Some(second_point.clone()));
                    }

                    if let Some(first) = first_point
                        && let Some(second) = second_point
                    {
                        return Some(first.middle(&second));
                    }
                }
                Instruction::FROM(from_label, shift) => {
                    if let Some(point) = self.resolve_for(from_label) {
                        self.coordinates
                            .entry(from_label)
                            .or_insert(Some(point.clone()));

                        return Some(point.add(&shift));
                    }
                }
                _ => {}
            }
        }

        None
    }

    fn resolve_all(&mut self) {
        for (label, instructions) in self.instructions.iter() {
            if let Some(Some(_)) = self.coordinates.get(*label) {
                continue;
            }
            
            for instruction in instructions {
                match instruction {
                    Instruction::FROM(from_label, shift) => {
                        if let Some(Some(point)) = self.coordinates.get(*from_label) {
                            println!("Added {}: {}", label, point.add(&shift));
                            self.coordinates.insert(*label, Some(point.add(&shift)));
                        }
                    }
                    Instruction::BETWEEN(first_label, second_label) => {
                        if let Some(Some(first)) = self.coordinates.get(*first_label)
                            && let Some(Some(second)) = self.coordinates.get(*second_label)
                        {
                            println!("Added {}: {}", label, first.middle(&second));
                            self.coordinates.insert(*label, Some(first.middle(&second)));
                        }
                    }
                    Instruction::MIDDLE(middle_label, edge_label) => {
                        if let Some(Some(middle)) = self.coordinates.get(*middle_label)
                            && let Some(Some(edge)) = self.coordinates.get(*edge_label)
                        {
                            println!("Added {}: {}", label, middle.with_edge_to_other_edge(&edge));
                            self.coordinates.insert(*label, Some(middle.with_edge_to_other_edge(&edge)));
                        }
                    }
                }
            }
        }
    }

    // fn resolve_all(&mut self) {
    //     for (label, instructions) in self.instructions.iter() {
    //         for instruction in instructions {
    //             match instruction {
    //                 // check if we can compute the coordinates of 'from_label' from 'label'
    //                 Instruction::FROM(from_label, shift) => {
    //                     if let Some(point) = self.coordinates.get(*label).unwrap()
    //                         && self.coordinates.get(*from_label).unwrap().is_none()
    //                     {
    //                         println!("Reverse FROM: {}", from_label);
    //                         self.coordinates
    //                             .insert(*from_label, Some(point.add(&shift.opposite())));
    //                     } else if let Some(point) = self.coordinates.get(*from_label).unwrap()
    //                         && self.coordinates.get(*label).unwrap().is_none()
    //                     {
    //                         println!("Reverse FROM: {}", label);
    //                         self.coordinates
    //                             .insert(*label, Some(point.add(&shift)));
    //                     }
    //                 }
    //                 // check if we know 2 of the 3 labels. if so, we can compute the 3 one
    //                 Instruction::BETWEEN(first_label, second_label) => {
    //                     // println!(
    //                     //     "{:?}: {:?}, {:?}",
    //                     //     self.coordinates.get(*label).unwrap(),
    //                     //     self.coordinates.get(*first_label).unwrap(),
    //                     //     self.coordinates.get(*second_label).unwrap()
    //                     // );
    //                     if let Some(middle) = self.coordinates.get(*label).unwrap()
    //                         && let Some(edge) = self.coordinates.get(*first_label).unwrap()
    //                         && self.coordinates.get(*second_label).unwrap().is_none()
    //                     {
    //                         println!("Reverse BETWEEN: {}", second_label);
    //                         self.coordinates
    //                             .insert(*second_label, Some(middle.with_edge_to_other_edge(edge)));
    //                     } else if let Some(middle) = self.coordinates.get(*label).unwrap()
    //                         && self.coordinates.get(*second_label).unwrap().is_none()
    //                         && let Some(edge) = self.coordinates.get(*first_label).unwrap()
    //                     {
    //                         println!("Reverse BETWEEN: {}", first_label);
    //                         self.coordinates
    //                             .insert(*first_label, Some(middle.with_edge_to_other_edge(edge)));
    //                     } else if self.coordinates.get(*label).unwrap().is_none()
    //                         && let Some(first_edge) = self.coordinates.get(*first_label).unwrap()
    //                         && let Some(second_edge) = self.coordinates.get(*second_label).unwrap()
    //                     {
    //                         println!("Reverse BETWEEN: {}", label);
    //                         self.coordinates
    //                             .insert(*label, Some(first_edge.middle(second_edge)));
    //                     }
    //                 }
    //                 _ => {},
    //             }
    //         }
    //     }

    //     for label in self.coordinates.clone().keys() {
    //         self.resolve_for(label);
    //     }

    //     // while let Some(label) = unresolved_labels.pop_back() {
    //     //     println!("{:?}", &unresolved_labels.as_slices());

    //     //     if self.resolve_for(label).is_none() {
    //     //         unresolved_labels.push_front(label);
    //     //     }
    //     // }

    fn get_unresolved_labels(&self) -> impl Iterator<Item = &'a str> {
        self.coordinates
            .clone()
            .into_iter()
            .filter_map(|(label, point)| point.is_none().then(|| label))
    }
}

#[derive(Debug)]
struct Instructions<'a>(HashMap<&'a str, Entry<'a>>);

// impl<'a, 'b: 'a> Instructions<'a> {
//     fn new(s: &'b str) -> anyhow::Result<Self> {
//         let mut instructions = HashMap::new();

//         for line in s.trim().lines() {
//             let (label, location) = Instructions::parse(line)?;

//             match location {}

//             instructions
//                 .entry(label)
//                 .and_modify(|r: &mut Vec<Instruction<'_>>| r.push(location.clone()))
//                 .or_insert(vec![location]);
//         }

//         Ok(Self(instructions))
//     }

//     fn resolve_for(&self, label: &str) -> Option<Point> {
//         let Some(instructions) = self.0.get(label) else {
//             return None;
//         };

//         for relation in instructions {
//             match relation {
//                 Instruction::LITERAL(point) => return Some(point.clone()),
//                 Instruction::BETWEEN(first_label, second_label) => {
//                     if let Some(first_point) = self.resolve_for(first_label)
//                         && let Some(second_point) = self.resolve_for(second_label)
//                     {
//                         return Some(first_point.middle(&second_point));
//                     }
//                 }
//                 Instruction::FROM(from_label, shift) => {
//                     if let Some(point) = self.resolve_for(from_label) {
//                         return Some(point.add(shift));
//                     }
//                 }
//             }
//         }

//         None
//     }

//     fn resolve_and_update_for(&mut self, label: &'a str) -> Option<Point> {
//         let Some(instructions) = self.0.get(label).cloned() else {
//             return None;
//         };

//         for relation in instructions {
//             match relation {
//                 Instruction::LITERAL(point) => return Some(point.clone()),
//                 Instruction::BETWEEN(first_label, second_label) => {
//                     let Some(first_point) = self.resolve_and_update_for(first_label) else {
//                         return None;
//                     };

//                     self.0
//                         .entry(|r| r.push(Instruction::LITERAL(first_point.clone())))
//                         .or_insert(vec![Instruction::LITERAL(first_point.clone())]);

//                     let Some(second_point) = self.resolve_and_update_for(second_label) else {
//                         return None;
//                     };
//                     self.0
//                         .entry(second_label)
//                         .and_modify(|r| r.push(Instruction::LITERAL(second_label.clone())))
//                         .or_insert(vec![Instruction::LITERAL(second_label.clone())]);

//                     let point = first_point.middle(&second_point);
//                     self.0
//                         .entry(second_label)
//                         .and_modify(|r| r.push(Instruction::LITERAL(second_label.clone())))
//                         .or_insert(vec![Instruction::LITERAL(second_label.clone())]);

//                     Ok(point)
//                 }
//                 Instruction::FROM(from_label, shift) => {
//                     let point = self
//                         .resolve_and_update_for(from_label)
//                         .map(|p| p.add(&shift))?;
//                     self.0.insert(label, Instruction::LITERAL(point.clone()));
//                     Ok(point)
//                 }
//             }
//         }
//     }

//     // fn resolve_all(&mut self) -> anyhow::Result<()> {
//     //     let mut unresolved_keys = Vec::new();

//     //     while let new_unresolved_keys = self.get_unresolved_keys()
//     //         && new_unresolved_keys != unresolved_keys
//     //     {
//     //         unresolved_keys = new_unresolved_keys;

//     //         for label in unresolved_keys.iter() {
//     //             if let Err(err) = self.resolve_and_update_for(label) {
//     //                 match err {
//     //                     InstructionError::KeyNotFound => {}
//     //                     InstructionError::GenericError(err) => return Err(err),
//     //                 }
//     //             }
//     //         }
//     //     }

//     //     Ok(())
//     // }

//     // fn get_unresolved_keys(&self) -> Vec<&'a str> {
//     //     self.instructions
//     //         .iter()
//     //         .filter_map(|(label, relation)| {
//     //             (!matches!(*relation, Entry::LITERAL(..))).then(|| label)
//     //         })
//     //         .cloned()
//     //         .collect::<Vec<_>>()
//     // }
// }

#[derive(Debug)]
enum Entry<'a> {
    LITERAL(Point),
    RELATION(Instruction<'a>),
}

impl<'a, 'b: 'a> Entry<'a> {
    fn parse(s: &'b str) -> anyhow::Result<(&'a str, Self)> {
        let mut line = s.split_whitespace();

        let Some(label) = line.next() else {
            anyhow::bail!("couldn't read 'is' after label in {}", s)
        };

        if !line.next().is_some_and(|s| s == "is") {
            anyhow::bail!("couldn't read 'is' after label in {}", s)
        }

        let Some(text_or_point) = line.next() else {
            anyhow::bail!("couldn't read after 'is' in {}", s)
        };

        // between case
        if text_or_point == "between" {
            let Some(first) = line.next() else {
                anyhow::bail!("couldn't read first label after 'between' in {}", s)
            };

            if !line.next().is_some_and(|s| s == "and") {
                anyhow::bail!(
                    "expected 'and' after first label in 'between' instruction in {}",
                    s
                )
            }

            let Some(second) = line.next() else {
                anyhow::bail!("couldn't read first label after 'between' in {}", s)
            };

            return Ok((label, Entry::RELATION(Instruction::BETWEEN(first, second))));
        }

        // literal case
        if text_or_point == "at" {
            let Some(coordinates) = line.next() else {
                anyhow::bail!("couldn't parse coordinates after 'at' in {}", s)
            };

            let point = Point::parse(coordinates, false)?;

            return Ok((label, Entry::LITERAL(point)));
        }

        // from case
        let Ok(point) = Point::parse(text_or_point, true) else {
            anyhow::bail!(
                "couldn't parse coordinates {} after 'is' in {}",
                text_or_point,
                s
            )
        };

        let text = line.next();

        if text.is_none() {
            return Ok((label, Entry::LITERAL(point)));
        }

        if text == Some("from") {
            let Some(from_label) = line.next() else {
                anyhow::bail!("expected label after 'from' in {}", s)
            };
            return Ok((label, Entry::RELATION(Instruction::FROM(from_label, point))));
        } else {
            anyhow::bail!("expected 'from' after coordinates in {}", s)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Instruction<'a> {
    FROM(&'a str, Point),
    BETWEEN(&'a str, &'a str),
    MIDDLE(&'a str, &'a str),
}

#[derive(Clone, Debug, PartialEq, PartialOrd, Eq, Ord)]
struct Point(i32, i32);

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self(x, y)
    }

    fn parse(s: &str, sign_char: bool) -> anyhow::Result<Self> {
        let Some((x, y)) = s.split_once(',') else {
            anyhow::bail!("couldn't parse coordinates after 'at' in {}", s)
        };

        Ok(Self::new(
            Self::parse_coordinate(x, sign_char)?,
            Self::parse_coordinate(y, sign_char)?,
        ))
    }

    fn parse_coordinate(s: &str, sign_char: bool) -> anyhow::Result<i32> {
        if !sign_char {
            return s.parse().context("couldn't parse coordinate");
        }

        let (sign, number) = s.split_at(1);

        match sign {
            "+" => number.parse().context("couldn't parse coordinate"),
            "-" => number
                .parse::<i32>()
                .map(|coord| -coord)
                .context("couldn't parse coordinate"),
            _ => anyhow::bail!("unknown sign in {}", s),
        }
    }

    fn add(&self, other: &Point) -> Point {
        Point(self.0 + other.0, self.1 + other.1)
    }

    fn middle(&self, other: &Point) -> Point {
        Point((self.0 + other.0) / 2, (self.1 + other.1) / 2)
    }

    // self = middle, edge = one edge of the BETWEEN triade
    fn with_edge_to_other_edge(&self, edge: &Point) -> Point {
        Point(2 * self.0 - edge.0, 2 * self.1 - edge.1)
    }

    fn opposite(&self) -> Point {
        Point(-self.0, -self.1)
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

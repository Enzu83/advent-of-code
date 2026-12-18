use anyhow;

use std::{fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let instructions = input
        .trim()
        .lines()
        .map(|l| Instruction::parse(l))
        .collect::<Result<Vec<_>, _>>()?;

    let mut logistic_software = LogisticSoftware::new(2026);
    
    for instruction in instructions {
        logistic_software.exec(instruction);
    }

    println!("Accumulator after instructions: {}", logistic_software.acc);


    Ok(())
}

#[derive(Debug)]
enum Operation {
    ADD(i64),
    SUB(i64),
}

#[derive(Debug)]
enum Condition {
    GREATER(i64),
    LESS(i64),
}

impl Condition {
    fn valid(&self, acc: i64) -> bool {
        match self {
            Condition::GREATER(val) => acc > *val,
            Condition::LESS(val) => acc < *val,
        }
    }
}

#[derive(Debug)]
struct Instruction {
    op: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn parse(s: &str) -> anyhow::Result<Self> {
        let mut words = s.split_whitespace();

        if words.next() != Some("acc") {
            anyhow::bail!("couldn't find first 'acc' in '{}'", s);
        }

        if words.next() != Some("=") {
            anyhow::bail!("couldn't find '=' sign in '{}'", s);
        }

        // holds the value for SUB op
        let Some(op_left_value) = words.next() else {
            anyhow::bail!("couldn't find left operation value in '{}'", s);
        };

        let Some(op_sign) = words.next() else {
            anyhow::bail!("couldn't find operation sign value in '{}'", s);
        };

        // holds the value for ADD op
        let Some(op_right_value) = words.next() else {
            anyhow::bail!("couldn't find right operation value in '{}'", s);
        };

        // construct operation based on its sign
        let op = match op_sign {
            "+" => {
                let op_right_value = Instruction::parse_value(op_right_value)?;
                Operation::ADD(op_right_value)
            }
            "-" => {
                let op_left_value = Instruction::parse_value(op_left_value)?;
                Operation::SUB(op_left_value)
            }
            other => anyhow::bail!("expected '+' or '-' for operation sign, got {}", other),
        };

        // no condition
        if words.clone().next().is_none() {
            return Ok(Self {
                op,
                condition: None,
            });
        }

        if words.next() != Some("if") {
            anyhow::bail!("expected keyword 'if' in '{}'", s);
        }

        if words.next() != Some("acc") {
            anyhow::bail!("expected keyword 'acc' after 'if' in '{}'", s);
        }

        let Some(condition_sign) = words.next() else {
            anyhow::bail!("not found sign after `if acc` in {}", s)
        };

        let Some(condition_value) = words.next() else {
            anyhow::bail!("not found value condition sign in {}", s)
        };

        let condition_value = condition_value.parse()?;

        let condition = match condition_sign {
            ">" => Condition::GREATER(condition_value),
            "<" => Condition::LESS(condition_value),
            other => anyhow::bail!("expected '>' or '<' for condition sign, got {}", other),
        };

        Ok(Self {
            op,
            condition: Some(condition),
        })
    }

    fn parse_value(val: &str) -> anyhow::Result<i64> {
        Ok(match val.chars().next() {
            Some('-') => -val[1..].parse::<i64>()?,
            _ => val.parse()?,
        })
    }
}

struct LogisticSoftware {
    acc: i64,
}

impl LogisticSoftware {
    fn new(acc: i64) -> Self {
        Self { acc }
    }

    fn exec(&mut self, instruction: Instruction) {
        if instruction.condition.is_some_and(|cond| !cond.valid(self.acc)) {
            return;
        }
        
        match instruction.op {
            Operation::ADD(val) => self.acc += val,
            Operation::SUB(val) => self.acc = val - self.acc,
        }
    }
}
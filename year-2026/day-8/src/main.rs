use anyhow;

use std::{fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let (seed, pwd_start, pwd_len) = decode_input(&input)?;

    let string_builder = StringBuilder::new(seed);

    println!("Password: {}", string_builder.get_password(pwd_start, pwd_len)?);

    Ok(())
}

// returns (seed, password start, password length)
fn decode_input(input: &str) -> anyhow::Result<(&str, usize, usize)> {
    let mut input = input.trim().lines();

    let Some(seed) = input.next() else {
        anyhow::bail!("not next line for seed")
    };

    let Ok(Instruction::SEED(seed)) = Instruction::decode(seed) else {
        anyhow::bail!("failed to decode seed from {}", seed)
    };

    let Some(pwd_start) = input.next() else {
        anyhow::bail!("not next line for password start")
    };

    let Ok(Instruction::PWDSTART(pwd_start)) = Instruction::decode(pwd_start) else {
        anyhow::bail!("failed to decode password start from {}", pwd_start)
    };

    let Some(pwd_len) = input.next() else {
        anyhow::bail!("not next line for password length")
    };

    let Ok(Instruction::PWDLEN(pwd_len)) = Instruction::decode(pwd_len) else {
        anyhow::bail!("failed to decode password length from {}", pwd_len)
    };

    Ok((seed, pwd_start, pwd_len))
}

enum Instruction<'a> {
    SEED(&'a str),
    PWDSTART(usize),
    PWDLEN(usize),
}

impl<'a, 'b: 'a> Instruction<'a> {
    fn decode(s: &'b str) -> anyhow::Result<Self> {
        let Some((key, value)) = s.split_once(": ") else {
            anyhow::bail!("couldn't split key and value with delimiter ': ' in {}", s)
        };

        match key {
            "Seed" => Ok(Self::SEED(value)),
            "Password start" => Ok(Self::PWDSTART(value.parse()?)),
            "Password length" => Ok(Self::PWDLEN(value.parse()?)),
            other => anyhow::bail!("unknown key {}", other),
        }
    }
}

struct StringBuilder<'a> {
    seed: &'a str,
}

impl<'a> StringBuilder<'a> {
    fn new(seed: &'a str) -> Self {
        Self { seed }
    }

    fn compute_n_string(s: &mut String, n: usize) -> anyhow::Result<()> {
        let Some(sequence) = s.as_str().get(n-1..2*n-1) else {
            anyhow::bail!("string {} too short for computing step {}", s, n)
        };

        s.push_str(&sequence.chars().rev().collect::<String>());
        Ok(())
    }

    fn compute_n(&self, n: usize) -> anyhow::Result<String> {
        let mut string = String::from(self.seed);

        for n in 1..n+1 {
            StringBuilder::compute_n_string(&mut string, n)?;
        }

        Ok(string)
    }

    fn get_password(&self, start: usize, length: usize) -> anyhow::Result<String> {
        let mut string = String::from(self.seed);

        let mut step = 1;
        
        while string.len() < start + length {
            StringBuilder::compute_n_string(&mut string, step)?;
            step += 1;
        }

        let Some(password) = string.get(start-1..start-1+length) else {
            anyhow::bail!("string {} not long enough for password start {} and length {}", string, start, length)
        };

        Ok(password.to_string())
    }
}

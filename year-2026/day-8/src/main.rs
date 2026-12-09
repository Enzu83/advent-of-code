use anyhow;

use std::{fs, io::Read};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let (seed, pwd_start, pwd_len) = decode_input(&input)?;

    let string_builder = StringBuilder::new(seed)?;

    println!(
        "Password: {}",
        string_builder.get_password_naive(pwd_start, pwd_len)?
    );

    print!(
        "100000000000000 password: {}",
        string_builder.get_password(pwd_start + 100000000000000, pwd_len)
    );

    println!();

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
    fn new(seed: &'a str) -> anyhow::Result<Self> {
        if seed.is_empty() {
            anyhow::bail!("cannot build StringBuilder with empty seed")
        }

        Ok(Self { seed })
    }

    fn compute_n_string(s: &mut String, n: usize) -> anyhow::Result<()> {
        let Some(sequence) = s.as_str().get(n - 1..2 * n - 1) else {
            anyhow::bail!("string {} too short for computing step {}", s, n)
        };

        s.push_str(&sequence.chars().rev().collect::<String>());
        Ok(())
    }

    // build the literal string at each step
    fn get_password_naive(&self, start: usize, length: usize) -> anyhow::Result<String> {
        let mut string = String::from(self.seed);

        let mut step = 1;

        while string.len() < start + length {
            StringBuilder::compute_n_string(&mut string, step)?;
            step += 1;
        }

        let Some(password) = string.get(start - 1..start - 1 + length) else {
            anyhow::bail!(
                "string {} not long enough for password start {} and length {}",
                string,
                start,
                length
            )
        };

        Ok(password.to_string())
    }

    // get the password letter by letter
    fn get_password(&self, start: usize, length: usize) -> String {
        // start iteration at `start-1` because the problem consider that the letter 1 is at index 0
        (start - 1..start - 1 + length)
            .map(|index| self.get_letter_at(index))
            .collect()
    }

    // Optimization: store progressively the resolved letters
    fn get_letter_at(&self, index: usize) -> char {
        // index is within the seed range
        if let Some(ch) = self.seed.chars().nth(index) {
            return ch;
        }

        // get which step does the index correspond to and where in the sequence of that step
        // the sequence index is from right to left since sequence is reversed
        let (step, step_index) = self.get_step_and_its_index_from(index);
        return self.get_letter_at(step - 1 + step_index);
    }

    // from an index, get the step which corresponds to the index + the index of the step sequence
    fn get_step_and_its_index_from(&self, index: usize) -> (usize, usize) {
        if index < self.seed.len() {
            return (0, index);
        }

        // shift indexes from after the seed section
        let shitfed_index = index - self.seed.len();

        let Some(step) =
            (1..index).find(|n| sum_of_n(n - 1) <= shitfed_index && sum_of_n(*n) > shitfed_index)
        else {
            panic!("didn't find step for {}", index)
        };

        let step_index = step - 1 - (shitfed_index - sum_of_n(step - 1));

        (step, step_index)
    }
}

fn sum_of_n(n: usize) -> usize {
    (n * (n + 1)) / 2
}

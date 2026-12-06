use anyhow::{self, Context};
use itertools::Itertools;

use std::{collections::HashSet, fs, io::Read, iter};

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    fs::File::open("input.txt")?.read_to_string(&mut input)?;
    solve(input)
}

fn solve(input: String) -> anyhow::Result<()> {
    let mut microwave = Microwave::try_from(input.as_ref())?;

    println!(
        "Sum of distinct numbers for 3 buttons: {}",
        microwave.distinct_numbers_n(3).iter().sum::<u32>()
    );

    println!(
        "Sum of distinct numbers: {}",
        microwave.distinct_numbers().iter().sum::<u32>()
    );

    Ok(())
}

struct Microwave {
    system: System,
    buttons: Box<[Button]>,
}

impl TryFrom<&str> for Microwave {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let buttons = value
            .trim()
            .split_whitespace()
            .map(|line| Button::try_from(line))
            .collect::<Result<Vec<_>, _>>()
            .context("cannot create microware")?
            .into_boxed_slice();

        Ok(Self {
            system: System::new(),
            buttons,
        })
    }
}

impl Microwave {
    pub fn value(&self) -> u32 {
        self.system.value()
    }

    pub fn reset(&mut self) {
        self.system.reset()
    }

    pub fn buttons(&self) -> &[Button] {
        &self.buttons
    }

    pub fn press_button(&mut self, idx: usize) {
        if let Some(button) = self.buttons.get(idx) {
            self.system.compute(button);
        }
    }

    pub fn distinct_numbers_n(&mut self, count: usize) -> HashSet<u32> {
        let mut numbers = HashSet::new();

        for sequence in iter::repeat_n(0..self.buttons().len(), count).multi_cartesian_product() {
            self.reset();
            sequence.into_iter().for_each(|idx| self.press_button(idx));
            numbers.insert(self.value());
        }

        numbers
    }

    pub fn distinct_numbers(&self) -> HashSet<u32> {
        let mut numbers = HashSet::new();

        let mut values = vec![0];

        while let Some(value) = values.pop() {
            self.buttons
                .iter()
                .map(|button| System::compute_button_result(value, button))
                .filter(|res| res.to_string().chars().count() <= 4)
                .for_each(|res| {
                    if numbers.insert(res) {
                        values.push(res);
                    }
                })
        }

        numbers
    }
}

struct System {
    value: u32,
}

impl System {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn value(&self) -> u32 {
        self.value
    }

    pub fn reset(&mut self) {
        self.value = 0
    }

    pub fn compute_button_result(value: u32, button: &Button) -> u32 {
        match button {
            Button::APPEND(digit) => 10 * value + digit,
            Button::MULTIPLY(digit) => value * digit,
            Button::DIVIDE(digit) => value / digit,
            Button::REPLACE(first, second) => value
                .to_string()
                .replace(&first.to_string(), &second.to_string())
                .parse()
                .unwrap_or_default(),
            Button::OCTAL => format!("{:o}", value).parse().unwrap_or_default(),
            Button::BACKSPACE => value / 10,
        }
    }

    pub fn compute(&mut self, button: &Button) {
        self.value = System::compute_button_result(self.value, button);
    }
}

enum Button {
    APPEND(u32),
    MULTIPLY(u32),
    DIVIDE(u32),
    REPLACE(u32, u32),
    OCTAL,
    BACKSPACE,
}

impl TryFrom<&str> for Button {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut chars = value.chars();

        // consume and check if first char is `[`
        anyhow::ensure!(
            chars.next() == Some('['),
            anyhow::anyhow!("no '[' at the beginning")
        );

        // consume and check if last char is `[`
        anyhow::ensure!(
            chars.next_back() == Some(']'),
            anyhow::anyhow!("no ']' at the end")
        );

        // otc and bksp: plain text
        match chars.as_str() {
            "oct" => return Ok(Button::OCTAL),
            "bksp" => return Ok(Button::BACKSPACE),
            _ => (),
        }

        // append: only numbers
        if let Ok(value) = chars.as_str().parse::<u32>() {
            return Ok(Button::APPEND(value));
        }

        // mult and div: get first char to check if it's '*' or '/'
        let mut cloned = chars.clone();
        let operation = cloned
            .next()
            .context("cannot get first inner char")?;

        if let Ok(value) = cloned.as_str().parse::<u32>() {
            match operation {
                '*' => return Ok(Button::MULTIPLY(value)),
                '/' => return Ok(Button::DIVIDE(value)),
                _ => (),
            };
        }

        // replace: number then "->" then number again
        let mut cloned = chars.clone();
        let first = cloned
            .next()
            .and_then(|c| c.to_digit(10))
            .context("cannot parse first char to number")?;
        let last = cloned
            .next_back()
            .and_then(|c| c.to_digit(10))
            .context("cannot parse last char to number")?;

        if cloned.as_str() == "->" {
            return Ok(Button::REPLACE(first, last));
        }

        anyhow::bail!("cannot process string")
    }
}

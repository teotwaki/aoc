use common::Answer;
use itertools::Itertools;
use rustc_hash::FxHashSet as HashSet;
use std::{iter::repeat_n, str::FromStr};

type IntType = u32;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Button {
    Replace(IntType, IntType),
    Multiply(IntType),
    Append(IntType),
    Divide(IntType),
    Backspace,
    Octal,
}

struct Microwave {
    timer: IntType,
}

fn replace_digits(n: IntType, from: IntType, to: IntType) -> IntType {
    let from = from.to_string().chars().nth(0).unwrap();
    let to = to.to_string().chars().nth(0).unwrap();

    n.to_string()
        .chars()
        .map(|c| if c == from { to } else { c })
        .collect::<String>()
        .parse()
        .unwrap()
}

fn convert_octal(n: IntType) -> IntType {
    format!("{n:o}").parse().unwrap()
}

impl Microwave {
    fn apply(&mut self, button: &Button) {
        self.timer = button.apply(self.timer);
    }
}

impl Button {
    fn is_additive(&self) -> bool {
        match self {
            Button::Append(_) | Button::Replace(_, _) => true,
            _ => false,
        }
    }

    fn apply(&self, i: IntType) -> IntType {
        use Button::*;

        match self {
            Backspace => i / 10,
            Multiply(n) => i * n,
            Append(n) => i * 10 + n,
            Divide(n) => i / n,
            Replace(from, to) => replace_digits(i, *from, *to),
            Octal => convert_octal(i),
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let button = match s {
            "bksp" => Button::Backspace,
            "oct" => Button::Octal,
            btn if btn.starts_with("*") => {
                let val = btn[1..].parse::<IntType>().unwrap();
                Button::Multiply(val)
            }
            btn if btn.starts_with("/") => {
                let val = btn[1..].parse::<IntType>().unwrap();
                Button::Divide(val)
            }
            btn if btn.contains("->") => {
                let mut values = btn.split("->").map(|s| s.parse::<IntType>().unwrap());
                Button::Replace(values.next().unwrap(), values.next().unwrap())
            }
            btn => {
                let val = btn.parse::<IntType>().unwrap();
                Button::Append(val)
            }
        };

        Ok(button)
    }
}

fn parse(s: &str) -> Vec<Button> {
    s.split_whitespace()
        .map(|s| &s[1..s.len() - 1])
        .map(|s| Button::from_str(s).unwrap())
        .collect()
}

fn simulate_timer(presses: &[&Button]) -> IntType {
    let mut microwave = Microwave { timer: 0 };
    presses.iter().for_each(|b| microwave.apply(b));

    microwave.timer
}

pub fn step1(s: &str) -> Answer {
    let buttons = parse(s);

    (1..=3)
        .flat_map(|k| repeat_n(buttons.iter(), k).multi_cartesian_product())
        .filter(|btns| btns.iter().any(|b| b.is_additive()))
        .map(|btns| simulate_timer(&btns))
        .unique()
        .sum::<IntType>()
        .into()
}

pub fn step2(s: &str) -> Answer {
    let buttons = parse(s);
    let mut stack = vec![0];
    let mut visited = HashSet::from_iter(stack.iter().copied());

    while let Some(timer) = stack.pop() {
        for button in &buttons {
            let updated = button.apply(timer);

            if updated > 9999 {
                continue;
            }

            if visited.insert(updated) {
                stack.push(updated);
            }
        }
    }

    visited.iter().sum::<IntType>().into()
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;

    const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn parse_extracts_correct_number_of_buttons() {
        assert_eq!(parse(INPUT).len(), 6);
    }

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(4268));
    }

    #[parameterized(input = { 123, 173 }, output = { 173, 255 })]
    fn convert_octal_correctly_converts_values(input: IntType, output: IntType) {
        assert_eq!(convert_octal(input), output);
    }

    #[parameterized(input = { (101, 1, 8), (0, 0, 8) }, output = { 808, 8 })]
    fn replace_properly_updates_digits(input: (IntType, IntType, IntType), output: IntType) {
        let mut mw = Microwave { timer: input.0 };

        mw.apply(&Button::Replace(input.1, input.2));

        assert_eq!(mw.timer, output);
    }

    #[test]
    fn divide_correctly_reduces_amount() {
        let mut mw = Microwave { timer: 118 };
        mw.apply(&Button::Divide(7));

        assert_eq!(mw.timer, 16);
    }

    #[test]
    fn backspace_correctly_removes_last_digit() {
        let mut mw = Microwave { timer: 26 };
        mw.apply(&Button::Backspace);

        assert_eq!(mw.timer, 2);
    }

    #[test]
    fn backspace_correctly_handles_less_than_10() {
        let mut mw = Microwave { timer: 6 };
        mw.apply(&Button::Backspace);

        assert_eq!(mw.timer, 0);
    }

    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Unsigned(35332647));
    }
}

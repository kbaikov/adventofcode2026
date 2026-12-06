use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

// from https://nickymeuleman.netlify.app/blog/aoc2026-day05/
fn parse(input: &str) -> Vec<Button> {
    input
        .split_ascii_whitespace()
        .map(|tok| match tok.trim_matches(['[', ']']) {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            s if s.starts_with('*') => Button::Mul(s[1..].parse().unwrap()),
            s if s.starts_with('/') => Button::Div(s[1..].parse().unwrap()),
            s if s.contains("->") => {
                let (a, b) = s.split_once("->").unwrap();
                Button::Replace(a.parse().unwrap(), b.parse().unwrap())
            }
            s => Button::Append(s.parse().unwrap()),
        })
        .collect()
}

const fn press(button: Button, val: u32) -> u32 {
    match button {
        Button::Append(d) => val * 10 + d,
        Button::Mul(n) => val * n,
        Button::Div(n) => val / n,
        Button::Bksp => val / 10,
        Button::Oct => {
            let mut n = val;
            let mut res = 0;
            let mut place = 1;
            while n > 0 {
                res += (n % 8) * place;
                n /= 8;
                place *= 10;
            }
            res
        }
        Button::Replace(from, to) => {
            if val == 0 {
                return if from == 0 { to } else { 0 };
            }
            let mut n = val;
            let mut res = 0;
            let mut place = 1;
            while n > 0 {
                let digit = n % 10;
                res += if digit == from { to } else { digit } * place;
                n /= 10;
                place *= 10;
            }
            res
        }
    }
}

pub fn part_one(input: &str) -> u64 {
    let buttons = parse(input);
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((val, steps)) = queue.pop_front() {
        if steps == 3 {
            continue;
        }
        for &btn in &buttons {
            let next = press(btn, val);
            if visited.insert(next) {
                queue.push_back((next, steps + 1));
            }
        }
    }

    visited.into_iter().map(u64::from).sum()
}

pub fn part_two(input: &str) -> u64 {
    let buttons = parse(input);
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([(0)]);

    while let Some(val) = queue.pop_front() {
        for &btn in &buttons {
            let next = press(btn, val);
            if next <= 9999 && visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    visited.into_iter().map(u64::from).sum()
}

fn main() {
    let stem = std::path::Path::new(file!())
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap();
    let args: Vec<String> = std::env::args().collect();
    let input = std::fs::read_to_string(format!("data/inputs/{stem}.txt")).unwrap();

    match args.get(1).map(std::string::String::as_str) {
        Some("1") => println!("{}", part_one(&input)),
        Some("2") => println!("{}", part_two(&input)),
        _ => {
            println!("Part 1: {}", part_one(&input));
            println!("Part 2: {}", part_two(&input));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(expected, part_one(input));
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(expected, part_two(input));
    }
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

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

pub fn part_one(input: &str) -> usize {
    dbg!(parse(&input));
    1
}

pub fn part_two(input: &str) -> usize {
    input.len()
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
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(expected, part_one(input));
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 1111)]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(expected, part_two(input));
    }
}

use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<usize> {
    let mut total = 0;
    let lookup = "roygbv";
    let mut current_index = lookup.chars().position(|x| x == 'r')? + 1;
    for c in input.trim().chars() {
        let new_char_index = lookup.chars().position(|x| x == c)? + 1;
        let jump = new_char_index.abs_diff(current_index);

        total += if jump == 0 {
            6
        } else if new_char_index < current_index {
            6 - jump
        } else {
            jump
        };
        current_index = new_char_index;
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<usize> {
    let input = input.trim();
    // let lookup = HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut counter: HashMap<char, usize> = HashMap::new();

    input
        .trim()
        .chars()
        .for_each(|item| *counter.entry(item).or_default() += 1);

    // from https://nickymeuleman.netlify.app/blog/aoc2026-day02/
    let loss = "oygbv"
        .chars()
        .into_iter()
        .position(|c| input.contains(c))
        .map_or(0, |i| 5 - i);

    Some(input.len() * 6 - loss)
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
        Some("1") => println!("{}", part_one(&input).unwrap()),
        Some("2") => println!("{}", part_two(&input).unwrap()),
        _ => {
            println!("Part 1: {}", part_one(&input).unwrap());
            println!("Part 2: {}", part_two(&input).unwrap());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let t = vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];
        for r in t {
            let result = part_one(r.0);
            assert_eq!(result, Some(r.1));
        }
    }

    #[test]
    fn test_part_two() {
        let t = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for r in t {
            let result = part_two(r.0);
            assert_eq!(result, Some(r.1));
        }
    }
}

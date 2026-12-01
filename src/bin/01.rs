use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<usize> {
    let mut counter: HashMap<_, usize> = HashMap::new();

    input
        .lines()
        .for_each(|item| *counter.entry(item).or_default() += 1);

    let mut counter_vec: Vec<_> = counter.iter().collect();
    counter_vec.sort_by(|a, b| b.1.cmp(&a.1));
    let ids: Vec<_> = counter_vec.into_iter().map(|(id, _)| id).collect();
    let t: usize = ids[..3]
        .into_iter()
        .map(|a| a.parse::<usize>().unwrap())
        .product();

    Some(t)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut counter: HashMap<_, usize> = HashMap::new();

    input
        .lines()
        .for_each(|item| *counter.entry(item).or_default() += 1);

    let mut counter_vec: Vec<_> = counter.iter().collect();
    counter_vec.sort_by_key(|a| a.1);
    let ids: Vec<_> = counter_vec.into_iter().map(|(id, _)| id).collect();
    let t: usize = ids[..3]
        .into_iter()
        .map(|a| a.parse::<usize>().unwrap())
        .product();

    Some(t)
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
    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_one() {
        let result = part_one(INPUT);
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(INPUT);
        assert_eq!(result, Some(193050));
    }
}

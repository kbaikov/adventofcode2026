use std::collections::{HashMap, HashSet};

type Graph = HashMap<i32, HashSet<i32>>;

// from https://nickymeuleman.netlify.app/blog/aoc2026-day06/
fn parse(input: &str) -> Graph {
    let mut result = Graph::default();
    for entry in input.trim().lines() {
        let (from, to) = entry.split_once("-").unwrap();
        let from = from.parse().unwrap();
        for id in to.split(',').map(|s| s.parse().unwrap()) {
            result.entry(from).or_default().insert(id);
            result.entry(id).or_default().insert(from);
        }
    }

    result
}

pub fn part_one(input: &str) -> i32 {
    let mut graph = parse(input);

    while graph.len() > 1 {
        let less_than_4_neighbours: Vec<_> = graph
            .iter()
            .filter(|(_, neighbours)| neighbours.len() < 4)
            .map(|(&id, _)| id)
            .collect();

        if less_than_4_neighbours.is_empty() {
            break;
        }

        // remove corners and edges (lights with fewer than 4 connections)
        for id in &less_than_4_neighbours {
            graph.remove(id);
        }

        // remove the previously removed corners and edges from remaining center
        // lights connections. This makes some center lights the new corners and edges.
        for neighbours in graph.values_mut() {
            neighbours.retain(|id| !less_than_4_neighbours.contains(id));
        }
    }
    // only one should remain
    *graph.keys().next().expect("expected a center light")
}

pub fn part_two(input: &str) -> i32 {
    let mut graph = parse(input);

    while graph.len() > 1 {
        let less_than_4_neighbours: Vec<_> = graph
            .iter()
            .filter(|(_, neighbours)| neighbours.len() < 4)
            .map(|(&id, _)| id)
            .collect();

        if less_than_4_neighbours.is_empty() {
            break;
        }

        // remove corners and edges (lights with fewer than 4 connections)
        for id in &less_than_4_neighbours {
            graph.remove(id);
        }

        // remove the previously removed corners and edges from remaining center
        // lights connections. This makes some center lights the new corners and edges.
        for neighbours in graph.values_mut() {
            neighbours.retain(|id| !less_than_4_neighbours.contains(id));
        }
    }
    // only one should remain
    *graph.keys().next().expect("expected a center light")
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
    #[case(
        "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        6
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(expected, part_one(input));
    }

    #[rstest]
    #[case(
        "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        35332647
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(expected, part_two(input));
    }
}

use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Write,
};

type Graph = HashMap<i32, HashSet<i32>>;
type Point = (i64, i64);

// from https://nickymeuleman.netlify.app/blog/aoc2026-day06/
fn parse(input: &str) -> Graph {
    let mut result = Graph::default();
    for entry in input.trim().lines() {
        let (from, to) = entry.split_once('-').unwrap();
        let from = from.parse().unwrap();
        for id in to.split(',').map(|s| s.parse().unwrap()) {
            result.entry(from).or_default().insert(id);
            result.entry(id).or_default().insert(from);
        }
    }

    result
}

fn part_one(input: &str) -> i32 {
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

/// Give every light a position.
/// The orientation is arbitrary (we may walk the first edge in either direction)
#[allow(clippy::cast_possible_wrap)]
fn build_grid(graph: &Graph) -> HashMap<i32, Point> {
    let size = graph.len().isqrt() as i64;
    let corner = *graph
        .iter()
        .find(|(_, n)| n.len() == 2)
        .expect("expected a corner")
        .0;

    let mut grid = HashMap::from([(corner, (0, 0))]);
    let mut last_row = vec![corner];

    // Top row: walk along the border
    for col in 1..size {
        let prev = last_row[last_row.len() - 1];
        let next = *graph[&prev]
            .iter()
            .find(|id| !grid.contains_key(id) && graph[id].len() <= 3)
            .expect("expected a border light");
        grid.insert(next, (0, col));
        last_row.push(next);
    }

    // Every other row: the light below `above` is its only unplaced neighbour.
    for row in 1..size {
        last_row = last_row
            .iter()
            .zip(0..)
            .map(|(above, col)| {
                let below = *graph[above]
                    .iter()
                    .find(|id| !grid.contains_key(id))
                    .expect("expected a light below");
                grid.insert(below, (row, col));
                below
            })
            .collect();
    }

    grid
}

/// The 8 ways to rotate/flip a square, as three boolean choices.
const fn orient((row, col): Point, variant: u8) -> Point {
    let swap_axes = variant & 1 != 0;
    let flip_first = variant & 2 != 0;
    let flip_second = variant & 4 != 0;

    let (first, second) = if swap_axes { (col, row) } else { (row, col) };
    (
        if flip_first { -first } else { first },
        if flip_second { -second } else { second },
    )
}

const ANCHORS: [(i32, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

fn part_two(input: &str) -> String {
    let graph = parse(input);
    let mut file = File::create("data/inputs/graph.dot").expect("must write to file");

    let _ = writeln!(
        file,
        r"graph Grid {{
  1 [style=filled,fillcolor=red]
  2 [style=filled,fillcolor=green]
  3 [style=filled,fillcolor=blue]
  2026 [style=filled,fillcolor=magenta]"
    );

    for (id, conns) in graph {
        for conn in &conns {
            let _ = writeln!(file, "  {id} -- {conn}");
        }
    }

    let _ = writeln!(file, r"}}");

    // use the generated file in https://dreampuf.github.io/GraphvizOnline/?engine=neato
    // println!("Part 2: 32,44");

    let graph = parse(input);
    let grid = build_grid(&graph);
    let (target_id, (target_row, target_col)) = ANCHORS[0];
    for variant in 0..8 {
        // Orient, then slide so the first anchor lands exactly on its target.
        let (row, col) = orient(grid[&target_id], variant);
        let (d_row, d_col) = (target_row - row, target_col - col);

        let place = |id: i32| {
            let (row, col) = orient(grid[&id], variant);
            (row + d_row, col + d_col)
        };

        if ANCHORS.iter().all(|&(id, target)| place(id) == target) {
            let (row, col) = place(2026);
            return format!("{row},{col}");
        }
    }

    panic!("no orientation matches the anchors");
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
}

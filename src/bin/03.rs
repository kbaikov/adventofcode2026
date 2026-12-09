// from https://nickymeuleman.netlify.app/blog/aoc2026-day03/
pub fn part_one(input: &str) -> usize {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let rows = grid.len();
    let cols = grid[0].len();

    let mut count = 0;
    for row in 0..rows {
        for col in 0..cols {
            if grid[row][col] != '#' {
                continue;
            }

            let max_size = (rows - row).min(cols - col);
            for size in 1..max_size {
                // has corners
                if grid[row + size][col] == '#'
                    && grid[row][col + size] == '#'
                    && grid[row + size][col + size] == '#'
                {
                    count += 1;
                }
            }
        }
    }

    count
}

// from https://nickymeuleman.netlify.app/blog/aoc2026-day03/
#[allow(clippy::cast_precision_loss)]
#[allow(clippy::cast_possible_wrap)]
#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_sign_loss)]
pub fn part_two(input: &str) -> usize {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let rows = grid.len() as i32;
    let cols = grid[0].len() as i32;

    let is_tree = |(row, col): (i32, i32)| -> bool {
        (0..rows).contains(&row)
            && (0..cols).contains(&col)
            && grid[row as usize][col as usize] == '#'
    };

    let mut count = 0;
    for row1 in 0..rows {
        for col1 in 0..cols {
            let corner1 = (row1, col1);
            if !is_tree(corner1) {
                continue;
            }

            for row2 in row1..rows {
                for col2 in col1 + 1..cols {
                    let corner2 = (row2, col2);
                    if !is_tree(corner2) {
                        continue;
                    }

                    let diff = (row2 - row1, col2 - col1);
                    let rot = (diff.1, -diff.0);

                    let corner3 = (row1 + rot.0, col1 + rot.1);
                    let corner4 = (row2 + rot.0, col2 + rot.1);

                    if is_tree(corner3) && is_tree(corner4) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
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
        "#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        ".#..#
.....
.....
.#..#
.....",
        1
    )]
    #[case(
        ".....
.....
.##..
.##..
.....",
        1
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    #[case(
        "#..#
.##.
.##.
#..#",
        2
    )]
    #[case(
        "#.#.#
.....
#.#.#
.....
#.#.#",
        5
    )]
    #[case(
        "#####
#####
#####
#####
#####",
        30
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(expected, part_one(input));
    }

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        ".#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..",
        1
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        6
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        6
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        196
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(expected, part_two(input));
    }
}

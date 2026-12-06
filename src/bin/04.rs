fn min_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();

    for pattern_len in 1..chars.len() {
        if fits_pattern(&chars, pattern_len) {
            return pattern_len;
        }
    }

    chars.len()
}

fn fits_pattern(chars: &[char], pattern_len: usize) -> bool {
    for index in 0..pattern_len {
        let mut expected = None;

        for &ch in chars[index..].iter().step_by(pattern_len) {
            if ch == '?' {
                continue;
            }

            match expected {
                None => expected = Some(ch),
                Some(colour) if colour != ch => return false,
                Some(_) => {}
            }
        }
    }

    true
}

// from https://nickymeuleman.netlify.app/blog/aoc2026-day04/
pub fn part_one(input: &str) -> usize {
    input.trim().lines().map(min_instructions).sum()
}

pub fn part_two(input: &str) -> usize {
    let big_barcode: String = input.trim().lines().collect();
    min_instructions(&big_barcode)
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
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        16
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(expected, part_one(input));
    }

    #[rstest]
    #[case(
        "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        16
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(expected, part_two(input));
    }
}

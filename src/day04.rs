use std::error::Error;
use std::fs;
use std::path::Path;

pub fn run() -> Result<(usize, usize), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day_4_1.txt");
    let input = fs::read_to_string(path)?;
    Ok(solve(&input))
}

fn solve(input: &str) -> (usize, usize) {
    let part1 = input.lines().map(min_instructions).sum();
    let barcode: String = input.lines().collect();
    let part2 = min_instructions(&barcode);
    (part1, part2)
}

fn min_instructions(barcode: &str) -> usize {
    for length in 1..barcode.len() {
        if fits(barcode, length) {
            return length;
        }
    }

    barcode.len()
}

fn fits(barcode: &str, length: usize) -> bool {
    let mut pattern = vec![b'?'; length];

    for (index, color) in barcode.bytes().enumerate() {
        if color == b'?' {
            continue;
        }

        let slot = &mut pattern[index % length];
        if *slot != b'?' && *slot != color {
            return false;
        }
        *slot = color;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::{min_instructions, solve};

    #[test]
    fn preserves_positions_of_unknown_colors() {
        // With two instructions, red and green would collide in the same slot.
        assert_eq!(min_instructions("r?g"), 3);
    }

    #[test]
    fn accepts_a_partial_final_repetition() {
        // Repeating blue and green can stop after the fifth color.
        assert_eq!(min_instructions("bgbgb"), 2);
    }

    #[test]
    fn joins_lines_before_checking_the_part_two_barcode() {
        // The two lines cost three instructions separately, and the joined barcode needs two.
        assert_eq!(solve("rg\r\nr\r\n"), (3, 2));
    }
}

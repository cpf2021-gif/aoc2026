use std::error::Error;
use std::fs;
use std::path::Path;

const COLORS: &[u8; 6] = b"roygbv";

pub fn run() -> Result<(usize, usize), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day_2_1.txt");
    let input = fs::read_to_string(path)?;
    let part1 = distance(&input)?;
    let part2 = rearranged_distance(&input)?;
    Ok((part1, part2))
}

fn distance(input: &str) -> Result<usize, Box<dyn Error>> {
    let cycle = COLORS.len();
    let mut current = 0;
    let mut total = 0;

    for instruction in input.trim().bytes() {
        let next = color_index(instruction)?;

        let steps = (next + cycle - current) % cycle;
        total += if steps == 0 { cycle } else { steps };
        current = next;
    }

    Ok(total)
}

fn rearranged_distance(input: &str) -> Result<usize, Box<dyn Error>> {
    let cycle = COLORS.len();
    let program = input.trim();
    let mut remaining = [0usize; COLORS.len()];

    for instruction in program.bytes() {
        let color = color_index(instruction)?;
        remaining[color] += 1;
    }

    let mut current = 0;
    let mut total = 0;

    for _ in 0..program.len() {
        for steps in (1..=cycle).rev() {
            let next = (current + steps) % cycle;
            if remaining[next] > 0 {
                remaining[next] -= 1;
                total += steps;
                current = next;
                break;
            }
        }
    }

    Ok(total)
}

fn color_index(instruction: u8) -> Result<usize, Box<dyn Error>> {
    COLORS
        .iter()
        .position(|&color| color == instruction)
        .ok_or_else(|| "invalid color instruction".into())
}

#[cfg(test)]
mod tests {
    use super::{distance, rearranged_distance};

    #[test]
    fn wraps_past_the_last_color() {
        // Red is one step ahead of violet across the cycle boundary.
        assert_eq!(distance("vr").unwrap(), 6);
    }

    #[test]
    fn advances_a_full_cycle_for_the_same_color() {
        // Each red instruction advances to the next red waypoint.
        assert_eq!(distance("rr").unwrap(), 12);
    }

    #[test]
    fn chooses_the_farthest_color_with_instructions_left() {
        // Either initial order leads to red, violet, violet, then orange.
        assert_eq!(rearranged_distance("ovvr").unwrap(), 19);
        assert_eq!(rearranged_distance("vrov").unwrap(), 19);
    }
}

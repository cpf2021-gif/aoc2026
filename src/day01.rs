use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;

pub fn run() -> Result<(u64, u64), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day_1_1.txt");
    let input = fs::read_to_string(path)?;
    let part1 = solve(&input, true)?;
    let part2 = solve(&input, false)?;
    Ok((part1, part2))
}

fn solve(input: &str, most_frequent_first: bool) -> Result<u64, Box<dyn Error>> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for token in input.split_whitespace() {
        let id = token.parse::<u64>()?;
        *counts.entry(id).or_insert(0) += 1;
    }

    if counts.len() < 3 {
        return Err("expected at least three distinct IDs".into());
    }

    let mut ranked: Vec<_> = counts.into_iter().collect();
    if most_frequent_first {
        ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    } else {
        ranked.sort_unstable_by_key(|&(id, count)| (count, id));
    }

    let answer = ranked.iter().take(3).map(|&(id, _)| id).product();
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::solve;

    const SAMPLE_INPUT: &str = "7\n9\n7\n5\n100\n9\n7\n5\n9\n7\n";

    #[test]
    fn multiplies_the_three_most_frequent_ids() {
        // The largest ID is the least frequent and is excluded from the product.
        assert_eq!(solve(SAMPLE_INPUT, true).unwrap(), 7 * 9 * 5);
    }

    #[test]
    fn multiplies_the_three_least_frequent_ids() {
        // The most frequent ID is excluded when ranking from least frequent.
        assert_eq!(solve(SAMPLE_INPUT, false).unwrap(), 9 * 5 * 100);
    }

    #[test]
    fn rejects_fewer_than_three_distinct_ids() {
        // Repeated IDs cannot fill the three positions on their own.
        let input = "1\n1\n2\n2\n";
        assert!(solve(input, true).is_err());
        assert!(solve(input, false).is_err());
    }
}

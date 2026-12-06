use std::collections::HashSet;
use std::error::Error;
use std::fs;
use std::path::Path;

pub fn run() -> Result<(usize, usize), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day_3_1.txt");
    let input = fs::read_to_string(path)?;
    let part1 = count_grid_aligned_squares(&input);
    let part2 = count_all_squares(&input);
    Ok((part1, part2))
}

fn count_grid_aligned_squares(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let height = grid.len();
    let width = grid.first().map_or(0, |row| row.len());
    let mut total = 0;

    for row in 0..height {
        for col in 0..width {
            if grid[row][col] != b'#' {
                continue;
            }

            let max_side = (height - 1 - row).min(width - 1 - col);
            for side in 1..=max_side {
                let bottom = row + side;
                let right = col + side;

                if grid[row][right] == b'#'
                    && grid[bottom][col] == b'#'
                    && grid[bottom][right] == b'#'
                {
                    total += 1;
                }
            }
        }
    }

    total
}

fn count_all_squares(input: &str) -> usize {
    let mut trees = HashSet::new();
    for (row, line) in input.lines().enumerate() {
        for (col, cell) in line.bytes().enumerate() {
            if cell == b'#' {
                trees.insert((row as isize, col as isize));
            }
        }
    }

    let mut matching_edges = 0;
    for &(ar, ac) in &trees {
        for &(br, bc) in &trees {
            if (ar, ac) == (br, bc) {
                continue;
            }

            let (dr, dc) = (br - ar, bc - ac);
            let corner1 = (ar + dc, ac - dr);
            let corner2 = (br + dc, bc - dr);
            if trees.contains(&corner1) && trees.contains(&corner2) {
                matching_edges += 1;
            }
        }
    }

    // Each square has four edges oriented with its interior on the rotated side.
    matching_edges / 4
}

#[cfg(test)]
mod tests {
    use super::{count_all_squares, count_grid_aligned_squares};

    #[test]
    fn counts_multiple_sizes_in_a_rectangular_grid() {
        // A 3-by-4 grid contains six side-1 and two side-2 squares.
        assert_eq!(count_grid_aligned_squares("####\n####\n####\n"), 8);
    }

    #[test]
    fn excludes_non_square_rectangles() {
        // The corners are three columns apart and only two rows apart.
        let input = "#..#\n....\n#..#\n";
        assert_eq!(count_grid_aligned_squares(input), 0);
        assert_eq!(count_all_squares(input), 0);
    }

    #[test]
    fn counts_a_rotated_square_once() {
        // Four directed edges describe the same tilted square.
        assert_eq!(count_all_squares(".#..\n...#\n#...\n..#.\n"), 1);
    }

    #[test]
    fn counts_both_orientations() {
        // The full 3-by-3 grid has five grid-aligned squares and one rotated one.
        assert_eq!(count_all_squares("###\n###\n###\n"), 6);
    }
}

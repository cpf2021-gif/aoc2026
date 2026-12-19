use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fs;
use std::path::Path;

type Connections = HashMap<u64, HashSet<u64>>;
type Point = (i64, i64);

pub fn run() -> Result<(u64, Point), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day_6_1.txt");
    let input = fs::read_to_string(path)?;
    solve(&input, [(47, 30), (29, 59), (56, 35)], 2026)
}

fn solve(input: &str, anchors: [Point; 3], target: u64) -> Result<(u64, Point), Box<dyn Error>> {
    let connections = parse_connections(input)?;
    let center = find_center(&connections)?;
    let positions = relative_positions(&connections)?;
    let target_position = locate_light(&positions, anchors, target)
        .ok_or("could not place the target light using the three reference lights")?;
    Ok((center, target_position))
}

fn parse_connections(input: &str) -> Result<Connections, Box<dyn Error>> {
    let mut connections = Connections::new();

    for line in input.lines() {
        let (light, neighbors) = line
            .split_once('-')
            .ok_or("expected a dash in a wire list")?;
        let light = light.trim().parse()?;
        for neighbor in neighbors.split(',') {
            let neighbor = neighbor.trim().parse()?;
            connections.entry(light).or_default().insert(neighbor);
            connections.entry(neighbor).or_default().insert(light);
        }
    }

    Ok(connections)
}

fn corners(connections: &Connections) -> impl Iterator<Item = u64> + '_ {
    connections
        .iter()
        .filter_map(|(&light, neighbors)| (neighbors.len() == 2).then_some(light))
}

fn distances(
    connections: &Connections,
    starts: impl IntoIterator<Item = u64>,
) -> HashMap<u64, i64> {
    let mut queue: VecDeque<_> = starts.into_iter().collect();
    let mut distances: HashMap<_, _> = queue.iter().map(|&light| (light, 0)).collect();

    while let Some(light) = queue.pop_front() {
        let next_distance = distances[&light] + 1;
        for &neighbor in &connections[&light] {
            if let Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn find_center(connections: &Connections) -> Result<u64, Box<dyn Error>> {
    // The center is the unique light farthest from its nearest corner.
    distances(connections, corners(connections))
        .into_iter()
        .max_by_key(|&(_, distance)| distance)
        .map(|(light, _)| light)
        .ok_or_else(|| "no corner lights found".into())
}

fn relative_positions(connections: &Connections) -> Result<HashMap<u64, Point>, Box<dyn Error>> {
    let mut corners = corners(connections);
    let a = corners.next().ok_or("no corner lights found")?;
    let from_a = distances(connections, [a]);
    let b = corners
        .min_by_key(|corner| from_a[corner])
        .ok_or("no adjacent corner found")?;
    let side = from_a[&b];
    let from_b = distances(connections, [b]);

    let positions = from_a
        .into_iter()
        .map(|(light, d_a)| {
            let d_b = from_b[&light];
            // A is at (0, 0) and B is at (side, 0).
            let x = (d_a + side - d_b) / 2;
            let y = d_a - x;
            (light, (x, y))
        })
        .collect();
    Ok(positions)
}

fn locate_light(
    positions: &HashMap<u64, Point>,
    anchors: [Point; 3],
    target: u64,
) -> Option<Point> {
    let [anchor1, anchor2, anchor3] = anchors;
    let first = *positions.get(&1)?;
    let second = *positions.get(&2)?;
    let third = *positions.get(&3)?;
    let target = *positions.get(&target)?;

    for swap_axes in [false, true] {
        for sign_x in [-1, 1] {
            for sign_y in [-1, 1] {
                let orient = |(x, y): Point| {
                    let (x, y) = if swap_axes { (y, x) } else { (x, y) };
                    (sign_x * x, sign_y * y)
                };

                let (x1, y1) = orient(first);
                let (dx, dy) = (anchor1.0 - x1, anchor1.1 - y1);
                let place = |point| {
                    let (x, y) = orient(point);
                    (x + dx, y + dy)
                };

                if place(second) == anchor2 && place(third) == anchor3 {
                    return Some(place(target));
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::{find_center, parse_connections, solve};
    use std::collections::HashSet;
    use std::fmt::Write;

    #[test]
    fn records_each_wire_once_at_both_ends() {
        // Repeated wire entries do not increase either light's neighbor count.
        let connections = parse_connections("23-18,18\n18-23\n").unwrap();
        assert_eq!(connections[&23], HashSet::from([18]));
        assert_eq!(connections[&18], HashSet::from([23]));
    }

    #[test]
    fn finds_the_center_of_a_five_by_five_grid() {
        // With row-major IDs starting at 1, the center is four steps from a corner.
        let mut input = String::new();
        for light in 1..=25 {
            if light % 5 != 0 {
                writeln!(input, "{light}-{}", light + 1).unwrap();
            }
            if light <= 20 {
                writeln!(input, "{light}-{}", light + 5).unwrap();
            }
        }

        let connections = parse_connections(&input).unwrap();
        assert_eq!(find_center(&connections).unwrap(), 13);
    }

    #[test]
    fn places_a_light_using_three_reference_coordinates() {
        // The anchors swap the grid axes, reverse both directions, and shift the origin.
        let input = "1-2,3\n2-8,5\n8-6\n3-5,7\n5-6,4\n6-9\n7-4\n4-9\n";
        let anchors = [(10, 20), (10, 19), (9, 20)];
        assert_eq!(solve(input, anchors, 6).unwrap(), (5, (9, 18)));
    }
}

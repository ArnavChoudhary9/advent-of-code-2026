const DAY: u8 = 2;

const WAYPOINTS: &str = "roygbv";

fn part1(data: &String) -> u64 {
    let track: Vec<char> = WAYPOINTS.chars().collect();
    let n = track.len();
    let mut pos = 0;
    let mut total = 0;

    for target in data.chars() {
        let mut steps = 0;

        loop {
            pos = (pos + 1) % n;
            steps += 1;
            if track[pos] == target {
                break;
            }
            assert!(steps <= n, "Target {} not found in track", target);
        }
        total += steps as u64;
    }

    total
}

fn part2(data: &String) -> u64 {
    // N = number of waypoints
    let n = data.chars().filter(|c| WAYPOINTS.contains(*c)).count() as u64;

    // Lowest track index among the colours present, ignoring r
    let lowest = data
        .chars()
        .filter(|&c| c != 'r')
        .filter_map(|c| WAYPOINTS.find(c))
        .min();

    match lowest {
        Some(m) => 6 * n - (6 - m as u64),
        None => 6 * n, // only r (or nothing) present
    }
}

fn main() {
    let data = &aoc2026::read_input_day(DAY);
    println!("Part 1: {}", part1(&data));
    println!("Part 2: {}", part2(&data));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let path = format!("{}/input/day{:02}.example.txt", env!("CARGO_MANIFEST_DIR"), DAY);
        let data = &aoc2026::read_file(&path);
        assert_eq!(part1(data), 0);
    }

    #[test]
    fn part2_example() {
        let path = format!("{}/input/day{:02}.example.txt", env!("CARGO_MANIFEST_DIR"), DAY);
        let data = &aoc2026::read_file(&path);
        assert_eq!(part2(data), 0);
    }
}

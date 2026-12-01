const DAY: u8 = _;

fn part1(data: &String) -> u64 {
    0 // placeholder
}

fn part2(_data: &String) -> u64 {
    0 // placeholder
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

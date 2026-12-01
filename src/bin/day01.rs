const DAY: u8 = 1;

use std::cmp::Reverse;
use std::collections::HashMap;

fn frequencies(data: &str) -> Vec<(u64, u64)> {
    let mut freq: HashMap<u64, u64> = HashMap::new();
    for line in data.lines() {
        let num: u64 = line.parse().expect("bad number");
        *freq.entry(num).or_insert(0) += 1;
    }
    freq.into_iter().collect()
}

fn product_of_first_3<K: Ord>(
    mut items: Vec<(u64, u64)>,
    key: impl Fn(&(u64, u64)) -> K,
) -> u64 {
    if items.len() > 3 {
        items.select_nth_unstable_by_key(2, &key);
    }
    items.iter().take(3).map(|&(num, _)| num).product()
}

fn part1(data: &str) -> u64 {
    product_of_first_3(frequencies(data), |&(num, count)| (Reverse(count), num))
}

fn part2(data: &str) -> u64 {
    product_of_first_3(frequencies(data), |&(num, count)| (count, num))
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
        assert_eq!(part1(data), 186276);
    }

    #[test]
    fn part2_example() {
        let path = format!("{}/input/day{:02}.example.txt", env!("CARGO_MANIFEST_DIR"), DAY);
        let data = &aoc2026::read_file(&path);
        assert_eq!(part2(data), 193050);
    }
}

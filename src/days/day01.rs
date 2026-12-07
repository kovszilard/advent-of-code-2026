use std::{collections::HashMap, fmt::format};

pub fn part1(input: &str) -> String {
    let numbers: Vec<u64> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| line.parse().unwrap())
        .collect();

    let mut map_num2count: HashMap<u64, u64> = HashMap::new();

    numbers.iter().for_each(|n| {
        let entry = map_num2count.entry(*n).or_insert(0);
        *entry += 1;
    });

    let mut top_3: Vec<(u64, u64)> = map_num2count.into_iter().collect();

    top_3.sort_by_key(|(num, count)| *count);
    let result = top_3.iter().rev().take(3).fold(1, |num, acc| num * acc.0);

    format!("{result}")
}

pub fn part2(input: &str) -> String {
    let numbers: Vec<u64> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| line.parse().unwrap())
        .collect();

    let mut map_num2count: HashMap<u64, u64> = HashMap::new();

    numbers.iter().for_each(|n| {
        let entry = map_num2count.entry(*n).or_insert(0);
        *entry += 1;
    });

    let mut bottom_3: Vec<(u64, u64)> = map_num2count.into_iter().collect();

    bottom_3.sort_by_key(|(num, count)| *count);
    let result = bottom_3.iter().take(3).fold(1, |num, acc| num * acc.0);

    format!("{result}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn p2() {
        assert_eq!(part2(EXAMPLE), "193050");
    }
}

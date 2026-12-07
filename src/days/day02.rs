use std::iter;

pub fn part1(input: &str) -> String {
    iter::once('r')
        .chain(input.chars())
        .collect::<Vec<char>>()
        .array_windows()
        .map(|&[init, end]| distance(&init, &end))
        .sum::<u64>()
        .to_string()
}

fn distance(init: &char, end: &char) -> u64 {
    let mut chars: Vec<char> = "roygbv".repeat(2).chars().collect();
    let actual_chars = chars.split_off(chars.iter().position(|c| c == init).unwrap());

    actual_chars
        .iter()
        .zip(vec![6].into_iter().chain(1..))
        .find(|(c, idx)| c == &end)
        .map(|(_, idx)| idx as u64)
        .unwrap()
}

fn max_path(input: &str) -> String {
    let mut remaining_path: Vec<char> = input.chars().collect();
    let mut current_pos = 'r';

    let mut target_path: String = "".to_string();

    while remaining_path.len() > 0 {
        let path_with_distances: Vec<(char, u64)> = remaining_path
            .iter()
            .cloned()
            .map(|c| (c, distance(&current_pos, &c)))
            .collect();

        let (max_idx, max_char, max_distance) = path_with_distances
            .iter()
            .enumerate()
            .map(|(idx, (char, distance))| (idx, char, distance))
            .max_by_key(|(max_idx, max_char, max_distance)| **max_distance)
            .unwrap();

        remaining_path.remove(max_idx);
        target_path.push(*max_char);
    }

    target_path
}

pub fn part2(input: &str) -> String {
    part1(&max_path(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "roygbv";
    const EXAMPLE2: &str = "vbgyor";
    const EXAMPLE3: &str = "vvvvvv";

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE1), "11");
        assert_eq!(part1(EXAMPLE2), "30");
        assert_eq!(part1(EXAMPLE3), "35");
    }

    #[test]
    fn p2() {
        assert_eq!(part2("vrvbvg"), "33");
        assert_eq!(part2("groovyyoyo"), "55");
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}

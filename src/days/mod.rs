pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;

pub type Solver = fn(&str) -> String;

/// Returns (part1, part2) for the given day, or None if not implemented yet.
pub fn get(day: u8) -> Option<(Solver, Solver)> {
    Some(match day {
        1 => (day01::part1, day01::part2),
        2 => (day02::part1, day02::part2),
        3 => (day03::part1, day03::part2),
        4 => (day04::part1, day04::part2),
        5 => (day05::part1, day05::part2),
        6 => (day06::part1, day06::part2),
        _ => return None,
    })
}

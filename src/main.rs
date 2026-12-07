use std::time::Instant;

use advent_of_code_2026::days;

fn main() {
    let arg = std::env::args().nth(1);
    let selected: Vec<u8> = match arg.as_deref() {
        Some(a) => vec![a.parse().expect("usage: cargo run [--release] -- [DAY]")],
        None => (1..=25).filter(|d| days::get(*d).is_some()).collect(),
    };

    for day in selected {
        let Some((part1, part2)) = days::get(day) else {
            eprintln!("Day {day}: not implemented");
            continue;
        };
        let path = format!("inputs/day{day:02}.txt");
        let Ok(input) = std::fs::read_to_string(&path) else {
            eprintln!("Day {day}: missing input file {path}");
            continue;
        };
        println!("Day {day:02}");
        for (n, solve) in [(1, part1), (2, part2)] {
            let start = Instant::now();
            let answer = solve(&input);
            println!("  part {n}: {answer:<20} ({:.2?})", start.elapsed());
        }
    }
}

use std::result;

pub fn part1(input: &str) -> String {
    let square: Vec<_> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect();
    let square: Vec<&[char]> = square.iter().map(Vec::as_slice).collect();

    let sub_squares = generate_sub_squares(&square);

    sub_squares
        .into_iter()
        .filter_map(|s| is_sub_square(&square, s).then_some(1))
        .sum::<u64>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let square: Vec<_> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect();
    let square: Vec<&[char]> = square.iter().map(Vec::as_slice).collect();

    let sub_squares: Vec<SubSquare> = generate_sub_squares(&square)
        .iter()
        .flat_map(|s| s.all_rotations())
        .collect();

    sub_squares
        .into_iter()
        .filter_map(|s| is_sub_square(&square, s).then_some(1))
        .sum::<u64>()
        .to_string()
}

fn is_sub_square(square: &[&[char]], sub_square: SubSquare) -> bool {
    let top_left = square[sub_square.top_left_idx.0][sub_square.top_left_idx.1];
    let top_right = square[sub_square.top_right_idx.0][sub_square.top_right_idx.1];
    let bottom_left = square[sub_square.bottom_left_idx.0][sub_square.bottom_left_idx.1];
    let bottom_right = square[sub_square.bottom_right_idx.0][sub_square.bottom_right_idx.1];

    top_left == '#' && top_right == '#' && bottom_left == '#' && bottom_right == '#'
}

#[derive(Debug)]
struct SubSquare {
    top_left_idx: (usize, usize),
    top_right_idx: (usize, usize),
    bottom_left_idx: (usize, usize),
    bottom_right_idx: (usize, usize),
}

impl SubSquare {
    pub fn side_size(&self) -> usize {
        self.top_right_idx.1 - self.top_left_idx.1 + 1
    }

    pub fn all_rotations(&self) -> Vec<SubSquare> {
        let allowed_roations = self.side_size() - 1;

        let mut result: Vec<SubSquare> = Vec::new();

        for rotate_by in 1..=allowed_roations {
            let rotated = SubSquare {
                top_left_idx: (self.top_left_idx.0, self.top_left_idx.1 + rotate_by),
                top_right_idx: (self.top_right_idx.0 + rotate_by, self.top_right_idx.1),
                bottom_left_idx: (self.bottom_left_idx.0 - rotate_by, self.bottom_left_idx.1),
                bottom_right_idx: (self.bottom_right_idx.0, self.bottom_right_idx.1 - rotate_by),
            };

            result.push(rotated);
        }
        result
    }
}

fn generate_sub_squares(square: &[&[char]]) -> Vec<SubSquare> {
    let mut result: Vec<SubSquare> = vec![];

    for side_len in 2..=square.len() {
        let row_corners: Vec<(usize, usize)> = (0..square[0].len())
            .collect::<Vec<usize>>()
            .windows(side_len)
            .map(|indexes| (*indexes.first().unwrap(), *indexes.last().unwrap()))
            .collect();

        let column_corners: Vec<(usize, usize)> = (0..square.len())
            .collect::<Vec<usize>>()
            .windows(side_len)
            .map(|indexes| (*indexes.first().unwrap(), *indexes.last().unwrap()))
            .collect();

        for row_corner in row_corners {
            for column_corner in &column_corners {
                result.push(SubSquare {
                    top_left_idx: (row_corner.0, column_corner.0),
                    top_right_idx: (row_corner.0, column_corner.1),
                    bottom_left_idx: (row_corner.1, column_corner.0),
                    bottom_right_idx: (row_corner.1, column_corner.1),
                });
            }
        }
    }

    result
}

fn get_culomn(column_idx: usize, square: &[&[char]]) -> Vec<char> {
    square.into_iter().map(|row| row[column_idx]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "\
#...#
.....
.....
.....
#...#";

    const EXAMPLE2: &str = "\
.#..#
.....
.....
.#..#
.....";

    const EXAMPLE3: &str = "\
.#...
....#
.....
#....
...#.";

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE1), "1");
        assert_eq!(part1(EXAMPLE2), "1");
    }

    #[test]
    fn p2() {
        assert_eq!(part2(EXAMPLE3), "1");
    }
}

/*
part 1:
we have a grid of 2 kinds of symbols, ´.´ for empty and ´#´ for a corner
and we have to count the number of squares in the input, where # makes up a single corner and we need
4 of them to be lined up to make a square

part 2:
the squares can be tilted, for example if there is a piece in 0,1 and 1,3, we should expect the other 2 corners to be in 2,0 and 3,2
*/

use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
    ops::{Add, Sub},
    time::Instant,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
struct Coord(i32, i32);

impl Add for Coord {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }
}
impl Sub for Coord {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0, self.1 - other.1)
    }
}

fn main() {
    let my_input = read_file("my_input.txt");

    part_1(&my_input);
    part_2(&my_input);
}

fn part_1(_my_input: &[String]) {
    let example_1 = read_file("example_1.txt");
    dbg!(&example_1);

    let example_1 = solution_1(&example_1);
    dbg!(&example_1);
    assert_eq!(example_1, 5);

    let start = Instant::now();
    let solution_1 = solution_1(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 1: {elapsed}µs");
    dbg!(solution_1);
}

fn part_2(_my_input: &[String]) {
    let example_2 = read_file("example_2.txt");
    dbg!(&example_2);

    let example_2 = solution_2(&example_2);
    dbg!(&example_2);
    assert_eq!(example_2, 6);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let (corner_vec, corner_set) = parse_input(input);
    find_squares(&corner_vec, &corner_set)
}

fn solution_2(input: &[String]) -> u64 {
    let (all_next, corner_set) = parse_input(input);
    let mut square_count = find_squares(&all_next, &corner_set);

    for (row_1_i, row_1) in all_next.iter().enumerate() {
        for coord_1 in row_1 {
            for row_2 in all_next[(row_1_i + 1)..].iter() {
                for coord_2 in row_2 {
                    if coord_2.1 <= coord_1.1 {
                        continue;
                    }
                    let diff = *coord_2 - *coord_1;
                    let rev_diff = Coord(diff.1, -diff.0);
                    let coord_3 = *coord_1 + rev_diff;
                    let coord_4 = *coord_2 + rev_diff;
                    if coord_3.1 < 0 || coord_4.0 < 0 {
                        continue;
                    }

                    if corner_set.contains(&coord_3) && corner_set.contains(&coord_4) {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}

fn find_squares(all_corners: &[Vec<Coord>], corner_set: &HashSet<Coord>) -> u64 {
    let mut count: u64 = 0;

    let h = all_corners.len();

    for row_i in 0..h {
        let row = &all_corners[row_i];
        for (i, corner) in row.iter().enumerate() {
            for next_corner in row[(i + 1)..].iter() {
                let diff = next_corner.1 - corner.1;
                let next_coord_1 = Coord(row_i as i32 + diff, corner.1);
                let next_coord_2 = Coord(row_i as i32 + diff, corner.1 + diff);
                if corner_set.contains(&next_coord_1) && corner_set.contains(&next_coord_2) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn parse_input(input: &[String]) -> (Vec<Vec<Coord>>, HashSet<Coord>) {
    let mut corners = HashSet::new();
    let mut corner_vec: Vec<Vec<Coord>> = vec![];
    for (row_i, row_chars) in input.iter().enumerate() {
        let mut row_vec: Vec<Coord> = vec![];
        for (col_i, c) in row_chars.char_indices() {
            if c == '#' {
                let coord = Coord(row_i as i32, col_i as i32);
                corners.insert(coord);
                row_vec.push(coord);
            };
        }
        corner_vec.push(row_vec);
    }
    (corner_vec, corners)
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

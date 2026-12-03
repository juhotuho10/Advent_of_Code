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
    time::Instant,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Corner {
    Corner,
    None,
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

fn find_next(col: &[Corner]) -> Vec<usize> {
    let mut all_next = vec![];
    for (i, x) in col.iter().enumerate() {
        if *x == Corner::Corner {
            all_next.push(i + 1);
        }
    }

    all_next
}

fn find_next_2d(grid: &[Vec<Corner>]) -> Vec<Vec<(usize, usize)>> {
    let mut all_next = vec![];
    for (row_i, col) in grid.iter().enumerate() {
        let mut col_coords = vec![];
        for (col_i, x) in col.iter().enumerate() {
            if *x == Corner::Corner {
                col_coords.push((row_i, col_i));
            }
        }

        all_next.push(col_coords);
    }

    all_next
}

fn solution_1(input: &[String]) -> u64 {
    let (corner_vec, corner_set) = parse_input(input);
    find_squares(&corner_vec, &corner_set)
}

fn solution_2(input: &[String]) -> u64 {
    let (corner_vec, corner_set) = parse_input(input);
    let mut square_count = find_squares(&corner_vec, &corner_set);
    let all_next = find_next_2d(&corner_vec);

    for (row_1_i, row_1) in all_next.iter().enumerate() {
        for coord_1 in row_1 {
            for row_2 in all_next[(row_1_i + 1)..].iter() {
                for coord_2 in row_2 {
                    if coord_2.1 <= coord_1.1 {
                        continue;
                    }
                    let diff = (
                        -(coord_2.0 as i32 - coord_1.0 as i32),
                        coord_2.1 as i32 - coord_1.1 as i32,
                    );

                    let rev_diff = (diff.1, diff.0);
                    let coord_3 = (
                        (coord_1.0 as i32 + rev_diff.0) as usize,
                        (coord_1.1 as i32 + rev_diff.1) as usize,
                    );
                    let coord_4 = (
                        (coord_2.0 as i32 + rev_diff.0) as usize,
                        (coord_2.1 as i32 + rev_diff.1) as usize,
                    );

                    if corner_set.contains(&coord_3) && corner_set.contains(&coord_4) {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}

fn find_squares(corner_vec: &[Vec<Corner>], corner_set: &HashSet<(usize, usize)>) -> u64 {
    let mut count: u64 = 0;
    let h = corner_vec.len();
    let l = corner_vec[0].len();

    let all_corners: Vec<Vec<(usize, usize)>> = find_next_2d(&corner_vec);

    for row_i in 0..h {
        let row = &corner_vec[row_i];
        for col_i in 0..l {
            if row[col_i] == Corner::Corner {
                for diff in find_next(&row[(col_i + 1)..]) {
                    let next_coord_1 = (row_i + diff, col_i);
                    let next_coord_2 = (row_i + diff, col_i + diff);
                    if corner_set.contains(&next_coord_1) && corner_set.contains(&next_coord_2) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn parse_input(input: &[String]) -> (Vec<Vec<Corner>>, HashSet<(usize, usize)>) {
    let mut corners = HashSet::new();
    let mut corner_vec = vec![];
    for (row_i, row_chars) in input.iter().enumerate() {
        let mut row_vec: Vec<Corner> = vec![];
        for (col_i, c) in row_chars.char_indices() {
            if c == '#' {
                corners.insert((row_i, col_i));
                row_vec.push(Corner::Corner);
            } else {
                row_vec.push(Corner::None);
            }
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

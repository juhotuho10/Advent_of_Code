/*
part 1:
we have a string of colors and a robot that goes from color to the next according to a program
we have a program and the program tells what next color we have to go to

part 2:
we have a program that we can rearrange, we have to rearrange the program so that the robot goes the furthest it can with the
rearrangement
*/

#![allow(clippy::ptr_arg)]
use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Colors {
    O,
    Y,
    G,
    B,
    V,
    R, // We start from R, and it is the furhtest color that we can travel to from the start, hence why it is the last
       // this is important for the ord implementation, we get the longst travel distnace with
       //  R -> V -> B -> G -> Y -> O
}

impl Colors {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Colors::R,
            'o' => Colors::O,
            'y' => Colors::Y,
            'g' => Colors::G,
            'b' => Colors::B,
            'v' => Colors::V,
            _ => unreachable!(),
        }
    }

    fn walk_colors() -> [Self; 6] {
        [
            Colors::R,
            Colors::O,
            Colors::Y,
            Colors::G,
            Colors::B,
            Colors::V,
        ]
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
    assert_eq!(example_1, 30);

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
    assert_eq!(example_2, 103);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let program = parse_input(input);
    let default_colors = Colors::walk_colors();

    let mut color_iter = default_colors.iter().cycle().skip(1);

    let mut traveled = 0;
    for c in program {
        while Some(&c) != color_iter.next() {
            traveled += 1;
        }
        traveled += 1;
    }

    traveled
}

fn solution_2(input: &[String]) -> u64 {
    let mut program = parse_input(input);
    let default_colors = Colors::walk_colors();
    let mut color_iter = default_colors.iter().cycle().skip(1);

    program.sort();
    program.reverse();

    let mut traveled = 0;
    for c in program {
        while Some(&c) != color_iter.next() {
            traveled += 1;
        }
        traveled += 1;
    }

    traveled
}

fn parse_input(input: &[String]) -> Vec<Colors> {
    input[0].chars().map(Colors::from_char).collect()
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

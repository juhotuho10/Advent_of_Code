/*
part 1:
we have a password gotten from a seed and parameters
the seed is a small string of letters for a starting point and the algorithm generates a longer string from the seed
each algorithm step takes the previous string as an input and makes a new string

On each step N (starting with N=1), find the N letters that start from the Nth letter in the string,
and copy those letters in the reverse order to the end of the string.
So, step 1 would use just the first letter of the string,
step 2 would use the 2 letters starting with the 2nd letter in the string,
step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.

12345132543315452315
12345 01 12 23 34 45 56 67 (index, count) chars to copy from previous to get the next one
5      1  2  3  4  5  6  7 == total len

when we add new chars, you can also remove 1 char from the start since we will never visit that anymore
but this required index shifting at each point, probably a good optimization regarless

part 2:

the same, except the password start is 100000000000000 further

*/

use std::{
    fs::File,
    io::{BufRead, BufReader},
    str::FromStr,
    time::Instant,
};

use ascii::{AsciiChar, AsciiString};

struct Password {
    seed: AsciiString,
    target_start: usize,
    target_len: usize,
}

impl Password {
    fn solve_previous_location(
        &self,
        mut password_start_i: usize,
        mut reverse: bool,
        locations_back: usize,
    ) -> (usize, bool, usize) {
        // first figure out what index range the password needs

        // then start generating the password until we get to that range

        // then take that range and reverse it, that is the password

        // get to the point where the next generation would get us tha password

        // and repeat this multiple times so that we map the range back to the original location

        let mut remaining = locations_back;
        let generations = loop {
            let password_end = password_start_i + self.target_len;
            if password_end <= self.seed.len() {
                break 0;
            }

            let mut generation = 0;
            let mut old_len = self.seed.len();
            let mut new_len = old_len;

            while new_len < password_end {
                old_len = new_len;
                generation += 1;
                new_len += generation;
            }

            if remaining == 0 || password_start_i < old_len {
                break generation;
            }

            let offset = password_start_i - old_len;
            password_start_i = (generation - 1) + (generation - offset - self.target_len);
            reverse = !reverse;
            remaining -= 1;
        };

        (password_start_i, reverse, generations)
    }

    fn solve_password(self) -> String {
        let locations_back = 3;
        let (password_start_i, reverse, generations) =
            self.solve_previous_location(self.target_start - 1, false, locations_back);

        //dbg!(password_start_i);

        let mut buf: Vec<AsciiChar> = self.seed.as_slice().to_vec();

        for i in 0..generations {
            let count = i + 1;
            let old_len = buf.len();
            buf.extend_from_within(i..i + count);
            buf[old_len..].reverse();
        }

        if reverse {
            buf[password_start_i..(password_start_i + self.target_len)]
                .iter()
                .rev()
                .collect::<AsciiString>()
                .to_string()
        } else {
            buf[password_start_i..(password_start_i + self.target_len)]
                .iter()
                .collect::<AsciiString>()
                .to_string()
        }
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
    assert_eq!(example_1, "dceacbed");

    let start = Instant::now();
    let solution_1 = solution_1(_my_input);
    let elapsed: u128 = start.elapsed().as_micros();
    println!("Time to solve problem 1: {elapsed}µs");
    dbg!(solution_1);
}

fn part_2(_my_input: &[String]) {
    let example_2 = read_file("example_2.txt");
    dbg!(&example_2);

    let example_2 = solution_2(&example_2);
    dbg!(&example_2);
    assert_eq!(example_2, "edebcaac");

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> String {
    let parsed = parse_input(input, 0);
    parsed.solve_password()
}

fn solution_2(input: &[String]) -> String {
    let parsed = parse_input(input, 100000000000000);
    parsed.solve_password()
}

fn parse_input(input: &[String], value_add: usize) -> Password {
    let (_, seed) = input[0].split_once(" ").unwrap();
    let start = input[1].split_whitespace().nth(2).unwrap();
    let length = input[2].split_whitespace().nth(2).unwrap();

    Password {
        seed: AsciiString::from_str(seed).unwrap(),
        target_start: start.parse::<usize>().unwrap() + value_add,
        target_len: length.parse::<usize>().unwrap(),
    }
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

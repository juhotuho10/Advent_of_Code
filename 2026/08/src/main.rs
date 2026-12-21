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

use ascii::AsciiString;

struct Password {
    seed: AsciiString,
    target_start: usize,
    target_len: usize,
}

impl Password {
    fn solve_password(mut self) -> String {
        let mut take_len_for_next = 1;
        let mut cumulative_password_start_i = 0;
        let mut cumulative_password_end_i = 1;
        let mut pw_len = self.seed.len();

        // first figure out what index range the password needs

        // then start generating the password until we get to that range

        // then take that range and reverse it, that is the password

        // get to the point where the next generation would get us tha password

        while pw_len < (self.target_start + self.target_len) {
            pw_len += take_len_for_next;
            cumulative_password_start_i += 1;
            cumulative_password_end_i += 2;

            take_len_for_next += 1
        }

        while pw_len != self.target_start + self.target_len {
            pw_len -= 1;
            cumulative_password_start_i += 1;
        }

        let password_start_i = cumulative_password_start_i;
        let password_end_i = password_start_i + self.target_len;

        for i in 0..password_start_i {
            let count = i + 1;
            let new_chars_slice: AsciiString =
                self.seed.as_slice()[i..(i + count)].iter().rev().collect();
            self.seed.extend(new_chars_slice.into_iter());
            dbg!(self.seed.len());
        }

        self.seed.as_slice()[password_start_i..password_end_i]
            .iter()
            .rev()
            .collect::<AsciiString>()
            .to_string()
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
    let elapsed = start.elapsed().as_micros();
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

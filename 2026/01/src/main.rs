/*
part 1:
We have 6 types of items that we need load into a train, and we have a list of container IDs
we need to get the 3 most common IDs in the list and get their product

part 2:
we need three more things, now the 3 least common IDs in the list and get their product

*/

#![allow(clippy::ptr_arg)]
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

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
    assert_eq!(example_1, 186276);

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
    assert_eq!(example_2, 193050);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let parsed: Vec<u32> = parse_input(input);

    let mut counts: HashMap<u32, u32> = HashMap::new();
    for k in parsed {
        let val = counts.entry(k).or_default();
        *val += 1;
    }

    let mut key_val: Vec<(u32, u32)> = counts.into_iter().collect();

    key_val.sort_by_key(|(_, count)| *count);
    key_val.reverse();

    key_val[..3].iter().map(|(i, _)| i).product::<u32>() as u64
}

fn solution_2(input: &[String]) -> u64 {
    let parsed: Vec<u32> = parse_input(input);

    let mut counts: HashMap<u32, u32> = HashMap::new();
    for k in parsed {
        let val = counts.entry(k).or_default();
        *val += 1;
    }

    let mut key_val: Vec<(u32, u32)> = counts.into_iter().collect();

    key_val.sort_by_key(|(_, count)| *count);

    key_val[..3].iter().map(|(i, _)| i).product::<u32>() as u64
}

fn parse_input(input: &[String]) -> Vec<u32> {
    input.iter().map(|s| s.parse::<u32>().unwrap()).collect()
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

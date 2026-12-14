/*
part 1:
We have a shipment of containers with barcodes attached to them
The barcodes are damaged so we need to repair them, the barcodes consist of repeating
r,o,y,g,b,v colors, and in parts where the barcode cannot be read, we have a '?' instead of a color
the `?` can be replaced with any color

we need to reprint the barcodes with shortest possible sequence of instructions
rgbrgbrgbr shortest way to print it is with 3 instructions
o??v???y can be expressed with 5 instructions: ovyvo

and the result is the minimum amount of instructions for each barcode summed together

part 2:
We dont actually have many different barcodes, it's a single long barcode
so
rro??
?g
?g???

would just be a barcode
rro???g?g???

but we still need to find the shortest sequence for the barcode

*/

use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

#[derive(Debug, PartialOrd, Ord, Clone, Copy, PartialEq, Eq)]
enum Colors {
    R,
    O,
    Y,
    G,
    B,
    V,
    Any,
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
            '?' => Colors::Any,
            _ => unreachable!(),
        }
    }

    fn matches(self, other: Self) -> bool {
        self == other || self == Colors::Any || other == Colors::Any
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Barcode(Vec<Colors>);

impl Barcode {
    fn min_inst_required(self) -> u64 {
        let mut middle = &self.0[..];

        // removing outer `?`
        while let Some(rest) = middle.strip_prefix(&[Colors::Any]) {
            middle = rest;
        }
        while let Some(rest) = middle.strip_suffix(&[Colors::Any]) {
            middle = rest;
        }

        if middle.is_empty() {
            //dbg!("only ?", 1, &self);
            return 1; // no colors
        }

        let mut pattern = Vec::with_capacity(middle.len());

        for i in 1..middle.len() {
            let (pattern_src, end) = middle.split_at(i);
            pattern.clear();
            pattern.extend_from_slice(pattern_src);

            let pattern_is_valid = end.chunks(i).all(|chunk| {
                let min_len = chunk.len().min(i);
                if min_len == 0 {
                    return true;
                }
                let pattern_slice = &mut pattern[..min_len];
                let chunk_slice = &chunk[..min_len];

                let all_match = pattern_slice
                    .into_iter()
                    .zip(chunk_slice.into_iter())
                    .all(|(p, &c)| Colors::matches(*p, c));

                if all_match {
                    //dbg!("old pattern", &pattern_slice, "old chunk", &chunk_slice);
                    for (p, c) in pattern_slice.iter_mut().zip(chunk_slice.iter()) {
                        if *p == Colors::Any && *c != Colors::Any {
                            *p = *c;
                        }
                    }

                    //dbg!("new pattern", &pattern_slice);
                }

                all_match
            });

            if pattern_is_valid {
                //dbg!("pattern return", i, &self);
                return i as u64;
            }
        }

        //dbg!("end return", middle.len(), &self);
        return middle.len() as u64;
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
    assert_eq!(example_1, 16);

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
    assert_eq!(example_2, 16);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let parsed = parse_input(input);

    parsed.into_iter().map(Barcode::min_inst_required).sum()
}

fn solution_2(input: &[String]) -> u64 {
    let long_barcode = parse_input_2(input);

    Barcode::min_inst_required(long_barcode)
}

fn parse_input(input: &[String]) -> Vec<Barcode> {
    let mut all_colors = vec![];

    for line in input {
        let colors = line.chars().map(Colors::from_char).collect();
        all_colors.push(Barcode(colors));
    }
    all_colors
}

fn parse_input_2(input: &[String]) -> Barcode {
    let joined_input = input.join("");

    let colors: Vec<Colors> = joined_input.chars().map(Colors::from_char).collect();

    Barcode(colors)
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

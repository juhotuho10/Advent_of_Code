/*
part 1:
We need to find a shovel and we have location instructions to find it,
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B

the instructions tell positions of letters and relative positions of letters from otheers
we need to find the shovel coordinates, in the above input, they are 10185,13797

part 2:

We need to find gigantic X, the coordinates of the X reveal the actual shovel position
problem is that we have some instructions that aren't fully solvable based on coordinates alone
but they need to be solved with contraints
*/

use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Coord {
    x: i32,
    y: i32,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Instruction {
    Relative {
        rel_to: String,
        coord_diff: (i32, i32),
    },
    Between {
        between_1: String,
        between_2: String,
    },
    HopFrom {
        origin: String,
        hop_1: String,
    },
}

fn solve_instructions(
    mut coords: HashMap<String, Coord>,
    mut instruction_vec: Vec<(&str, &Instruction)>,
) -> HashMap<String, Coord> {
    let mut missed_instructions: Vec<(&str, &Instruction)> = vec![];
    let mut progressed = true;
    while progressed {
        instruction_vec.append(&mut missed_instructions);
        progressed = false;
        while let Some((name, inst)) = instruction_vec.pop() {
            if coords.contains_key(name) {
                continue;
            }
            match &inst {
                Instruction::Relative { rel_to, coord_diff } => {
                    if let Some(rel_coords) = coords.get(rel_to) {
                        let new_x = rel_coords.x + coord_diff.0;
                        let new_y = rel_coords.y + coord_diff.1;

                        coords.insert(name.to_string(), Coord { x: new_x, y: new_y });
                        progressed = true;
                        continue;
                    }
                }
                Instruction::Between {
                    between_1,
                    between_2,
                } => {
                    if let Some(between_1_coords) = coords.get(between_1)
                        && let Some(between_2_coords) = coords.get(between_2)
                    {
                        let new_x = (between_1_coords.x + between_2_coords.x) / 2;
                        let new_y = (between_1_coords.y + between_2_coords.y) / 2;

                        coords.insert(name.to_string(), Coord { x: new_x, y: new_y });
                        progressed = true;
                        continue;
                    }
                }
                Instruction::HopFrom { origin, hop_1 } => {
                    if let Some(origin_coords) = coords.get(origin)
                        && let Some(hop_coords) = coords.get(hop_1)
                    {
                        let diff_x = hop_coords.x - origin_coords.x;
                        let diff_y = hop_coords.y - origin_coords.y;
                        let new_x: i32 = hop_coords.x + diff_x;
                        let new_y = hop_coords.y + diff_y;

                        coords.insert(name.to_string(), Coord { x: new_x, y: new_y });
                        progressed = true;
                        continue;
                    }
                }
            }
            missed_instructions.push((name, inst));
        }
    }
    coords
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
    assert_eq!(&example_1, "10185,13797");

    let start = Instant::now();
    let solution_1 = solution_1(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 1: {elapsed}µs");
    dbg!(solution_1);
}

fn part_2(_my_input: &[String]) {
    let example_2 = read_file("example_2.txt");
    dbg!(&example_2);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    assert_eq!(solution_2, "15118,10591");
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> String {
    let (coords, instructions) = parse_input(input);

    let shovel_instructions: Vec<(&str, &Instruction)> =
        find_location_instructions("SHOVEL", &instructions);
    let coords = solve_instructions(coords, shovel_instructions);

    let shovel_coords = coords["SHOVEL"];

    return format!("{},{}", shovel_coords.x, shovel_coords.y);
}

fn solution_2(input: &[String]) -> String {
    let (coords, instructions) = parse_input_2(input);

    let shovel_instructions: Vec<(&str, &Instruction)> =
        find_location_instructions("X", &instructions);

    dbg!(&shovel_instructions);

    let new_coords = solve_instructions(coords, shovel_instructions);

    let x_coords = new_coords["X"];

    return format!("{},{}", x_coords.x, x_coords.y);
}

fn find_location_instructions<'a>(
    final_location: &'static str,
    all_instructions: &'a HashMap<String, Vec<Instruction>>,
) -> Vec<(&'a str, &'a Instruction)> {
    let mut inst_queue: Vec<&str> = vec![final_location];
    let mut ext_queue: Vec<&str> = vec![];

    let mut final_location_instructions: HashSet<(&str, &Instruction)> = HashSet::new();

    loop {
        while let Some(name) = inst_queue.pop() {
            match all_instructions.get(name) {
                Some(inst_vec) => {
                    for inst in inst_vec {
                        if !final_location_instructions.insert((name, inst)) {
                            continue;
                        }
                        match inst {
                            Instruction::Relative {
                                rel_to,
                                coord_diff: _,
                            } => {
                                ext_queue.push(rel_to);
                            }
                            Instruction::Between {
                                between_1,
                                between_2,
                            } => {
                                ext_queue.push(between_1);
                                ext_queue.push(between_2);
                            }
                            Instruction::HopFrom { origin, hop_1 } => {
                                ext_queue.push(origin);
                                ext_queue.push(hop_1);
                            }
                        }
                    }
                }

                None => {}
            }
        }
        if ext_queue.is_empty() {
            break;
        }
        inst_queue = ext_queue;
        ext_queue = vec![];
    }

    final_location_instructions.into_iter().collect()
}

fn parse_input(input: &[String]) -> (HashMap<String, Coord>, HashMap<String, Vec<Instruction>>) {
    let mut coords: HashMap<String, Coord> = HashMap::new();
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in input {
        let split: Vec<&str> = line.splitn(3, " ").collect();
        let name = split[0].to_string();
        let rest = split[2];

        if rest.starts_with("at") {
            //at 15198,10391
            let (_, coord_str) = rest.split_once(" ").unwrap();
            let (x_str, y_str) = coord_str.split_once(",").unwrap();
            let x: i32 = x_str.parse().unwrap();
            let y: i32 = y_str.parse().unwrap();
            coords.insert(name, Coord { x, y });
        } else if rest.starts_with("between") {
            //between CVBMDK and KCH
            let (_, mame_str) = rest.split_once(" ").unwrap();
            let (between_1, between_2) = mame_str.split_once(" and ").unwrap();
            let prev_instructions = instructions.entry(name).or_default();
            prev_instructions.push(Instruction::Between {
                between_1: between_1.to_string(),
                between_2: between_2.to_string(),
            });
        } else {
            //+169,-210 from QSMDNR
            let (coord_str, rel_to) = rest.split_once(" from ").unwrap();
            let (x_str, y_str) = coord_str.split_once(",").unwrap();
            let x: i32 = x_str.parse().unwrap();
            let y: i32 = y_str.parse().unwrap();

            let prev_instructions = instructions.entry(name).or_default();
            prev_instructions.push(Instruction::Relative {
                rel_to: rel_to.to_string(),
                coord_diff: (x, y),
            });
        }
    }

    (coords, instructions)
}

fn parse_input_2(input: &[String]) -> (HashMap<String, Coord>, HashMap<String, Vec<Instruction>>) {
    let mut coords: HashMap<String, Coord> = HashMap::new();
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in input {
        let split: Vec<&str> = line.splitn(3, " ").collect();
        let name = split[0].to_string();
        let rest = split[2];

        if rest.starts_with("at") {
            //at 15198,10391
            let (_, coord_str) = rest.split_once(" ").unwrap();
            let (x_str, y_str) = coord_str.split_once(",").unwrap();
            let x: i32 = x_str.parse().unwrap();
            let y: i32 = y_str.parse().unwrap();
            coords.insert(name, Coord { x, y });
        } else if rest.starts_with("between") {
            //between CVBMDK and KCH
            let (_, mame_str) = rest.split_once(" ").unwrap();
            let (between_1, between_2) = mame_str.split_once(" and ").unwrap();
            let between_1 = between_1.to_string();
            let between_2 = between_2.to_string();

            let prev_instructions = instructions.entry(name.clone()).or_default();
            prev_instructions.push(Instruction::Between {
                between_1: between_1.clone(),
                between_2: between_2.clone(),
            });

            let prev_instructions = instructions.entry(between_2.clone()).or_default();
            prev_instructions.push(Instruction::HopFrom {
                origin: between_1.clone(),
                hop_1: name.clone(),
            });

            let prev_instructions = instructions.entry(between_1).or_default();
            prev_instructions.push(Instruction::HopFrom {
                origin: between_2,
                hop_1: name,
            });
        } else {
            //+169,-210 from QSMDNR
            let (coord_str, rel_to) = rest.split_once(" from ").unwrap();
            let (x_str, y_str) = coord_str.split_once(",").unwrap();
            let x: i32 = x_str.parse().unwrap();
            let y: i32 = y_str.parse().unwrap();
            let rel_to = rel_to.to_string();

            let prev_instructions = instructions.entry(name.clone()).or_default();
            prev_instructions.push(Instruction::Relative {
                rel_to: rel_to.clone(),
                coord_diff: (x, y),
            });

            let prev_instructions = instructions.entry(rel_to).or_default();
            prev_instructions.push(Instruction::Relative {
                rel_to: name,
                coord_diff: (-x, -y),
            });
        }
    }

    (coords, instructions)
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

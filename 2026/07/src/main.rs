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

use kasuari::{Solver, Strength, Variable, WeightedRelation::EQ};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

#[derive(Debug)]
enum Constraint {
    At {
        name: String,
        x: i32,
        y: i32,
    },
    Relative {
        name: String,
        rel_to: String,
        dx: i32,
        dy: i32,
    },
    Between {
        name: String,
        first: String,
        second: String,
    },
}

#[derive(Clone, Copy, Default)]
struct Point {
    x: Variable,
    y: Variable,
}

fn main() {
    let my_input = read_file("my_input.txt");

    part_1(&my_input);
    part_2(&my_input);
}

fn part_1(my_input: &[String]) {
    let example_1 = read_file("example_1.txt");
    dbg!(&example_1);

    let example_1 = solution_1(&example_1);
    dbg!(&example_1);
    assert_eq!(&example_1, "10185,13797");

    let start = Instant::now();
    let solution_1 = solution_1(my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 1: {elapsed}µs");
    dbg!(solution_1);
}

fn part_2(my_input: &[String]) {
    let example_2 = read_file("example_2.txt");
    dbg!(&example_2);

    let start = Instant::now();
    let solution_2 = solution_2(my_input);
    assert_eq!(solution_2, "15118,10591");
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> String {
    let constraints = parse_constraints(input);
    let mut points = HashMap::new();
    let solver = create_solver(&constraints, &mut points);
    let target = points.get("SHOVEL").unwrap();
    format!(
        "{},{}",
        solver.get_value(target.x).round() as i32,
        solver.get_value(target.y).round() as i32
    )
}

fn solution_2(input: &[String]) -> String {
    let constraints = parse_constraints(input);
    let mut points = HashMap::new();
    let solver = create_solver(&constraints, &mut points);
    let target = points.get("X").unwrap();
    format!(
        "{},{}",
        solver.get_value(target.x).round() as i32,
        solver.get_value(target.y).round() as i32
    )
}

fn parse_constraints(input: &[String]) -> Vec<Constraint> {
    fn parse_pair(value: &str) -> (i32, i32) {
        let (x, y) = value.split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    }

    input
        .iter()
        .map(|line| {
            let split: Vec<&str> = line.splitn(3, ' ').collect();
            let name = split[0].to_string();
            let rest = split[2];

            if let Some(coord_str) = rest.strip_prefix("at ") {
                let (x, y) = parse_pair(coord_str);
                Constraint::At { name, x, y }
            } else if let Some(names) = rest.strip_prefix("between ") {
                let (first, second) = names.split_once(" and ").unwrap();
                Constraint::Between {
                    name,
                    first: first.to_string(),
                    second: second.to_string(),
                }
            } else {
                let (diff, rel_to) = rest.split_once(" from ").unwrap();
                let (dx, dy) = parse_pair(diff);
                Constraint::Relative {
                    name,
                    rel_to: rel_to.to_string(),
                    dx,
                    dy,
                }
            }
        })
        .collect()
}

fn create_solver<'a>(
    constraints: &'a [Constraint],
    points: &mut HashMap<&'a str, Point>,
) -> Solver {
    fn get_point<'a>(points: &mut HashMap<&'a str, Point>, name: &'a str) -> Point {
        *points.entry(name).or_default()
    }

    let mut solver = Solver::new();

    for constraint in constraints {
        match constraint {
            Constraint::At { name, x, y } => {
                let point = get_point(points, name);
                solver
                    .add_constraints([
                        point.x | EQ(Strength::REQUIRED) | f64::from(*x),
                        point.y | EQ(Strength::REQUIRED) | f64::from(*y),
                    ])
                    .unwrap();
            }
            Constraint::Relative {
                name,
                rel_to,
                dx,
                dy,
            } => {
                let point = get_point(points, name);
                let relative = get_point(points, rel_to);
                solver
                    .add_constraints([
                        point.x | EQ(Strength::REQUIRED) | (relative.x + f64::from(*dx)),
                        point.y | EQ(Strength::REQUIRED) | (relative.y + f64::from(*dy)),
                    ])
                    .unwrap();
            }
            Constraint::Between {
                name,
                first,
                second,
            } => {
                let point = get_point(points, name);
                let first = get_point(points, first);
                let second = get_point(points, second);
                solver
                    .add_constraints([
                        point.x | EQ(Strength::REQUIRED) | ((first.x + second.x) / 2.0),
                        point.y | EQ(Strength::REQUIRED) | ((first.y + second.y) / 2.0),
                    ])
                    .unwrap();
            }
        }
    }

    solver
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

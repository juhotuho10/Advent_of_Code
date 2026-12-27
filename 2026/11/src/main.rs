/*
part 1:

we are inside a warehouse and we lost our logistics software tracking where items are located.
We have the old logistics software. if we run it with staring input of 2026 we should get the

part 2:

we actually need count how many starting numbers would lead to number 2026

*/

use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

use crate::NumAccOrder::{AccFirst, AccLast};

#[derive(Debug, Clone)]
struct Program {
    acc: i64,
    instructions: Vec<Instruction>,
}

impl Program {
    fn parse_input(input: &[String]) -> Self {
        let mut instructions = vec![];

        for line in input {
            let line = line.strip_prefix("acc = ").unwrap();
            let mut splits = line.split(" if ");

            let operation = splits.next().unwrap();
            let cond: Option<Comp> = splits.next().map(|cond| {
                let cond_str = cond.strip_prefix("acc ").unwrap();
                match cond_str.chars().next().unwrap() {
                    '<' => {
                        let num: i64 = cond_str.split_whitespace().last().unwrap().parse().unwrap();
                        Comp::lt(num)
                    }
                    '>' => {
                        let num: i64 = cond_str.split_whitespace().last().unwrap().parse().unwrap();
                        Comp::gt(num)
                    }
                    _ => unreachable!("unknown gt or lt"),
                }
            });

            let acc_op = match operation.strip_prefix("acc ") {
                Some(rest) => {
                    let op = match rest.chars().next().unwrap() {
                        '-' => Op::neg,
                        '+' => Op::pos,
                        _ => unreachable!("unknown op"),
                    };

                    let num: i64 = rest.split_whitespace().last().unwrap().parse().unwrap();

                    AccFirst(op, num)
                }
                None => {
                    let mut split = operation.split_whitespace();
                    let num: i64 = split.next().unwrap().parse().unwrap();
                    let op = match split.next().unwrap() {
                        "-" => Op::neg,
                        "+" => Op::pos,
                        _ => unreachable!("unknown op"),
                    };

                    AccLast(num, op)
                }
            };

            instructions.push(Instruction { cond, acc_op });
        }

        Program {
            acc: 2026,
            instructions,
        }
    }

    fn run_program(mut self) -> i64 {
        for Instruction { cond, acc_op } in self.instructions {
            if let Some(condition) = cond {
                match condition {
                    Comp::gt(num) => {
                        if self.acc < num {
                            continue;
                        }
                    }
                    Comp::lt(num) => {
                        if self.acc > num {
                            continue;
                        }
                    }
                }
            }

            self.acc = match acc_op {
                AccFirst(Op::neg, num) => self.acc - num,
                AccFirst(Op::pos, num) => self.acc + num,
                AccLast(num, Op::neg) => num - self.acc,
                AccLast(num, Op::pos) => num + self.acc,
            };
        }

        self.acc
    }

    fn find_2026_numbers(self) -> u64 {
        //let rev_ops: Vec<Instruction> = self.instructions.into_iter().rev().collect();
        // Program::backwards_recursive_find(&rev_ops, 2026)
        self.range_find()
    }

    fn backwards_recursive_find(remaining_ops: &[Instruction], acc: i64) -> u64 {
        // failed attempt 1, takes way too much time
        // the approach here is to start from 2026 at the end, apply the operations backwards
        // and when we find the number that least to the 2026, we just return 1 and keep a cumulative sum
        // to find how many numbers would lead to 2026, problem is that we would need to iterate possibly trillions of different paths
        // just the get to the integer where we started from, so it's a no go
        match remaining_ops.first() {
            Some(Instruction { cond, acc_op }) => {
                let num_before_op = match acc_op {
                    AccFirst(Op::neg, num) => acc + num,
                    AccFirst(Op::pos, num) => acc - num,
                    AccLast(num, Op::neg) => -acc + num,
                    AccLast(num, Op::pos) => acc - num,
                };

                let total = match cond {
                    Some(condition) => match condition {
                        &Comp::gt(compare_num) => {
                            let mut total = 0;
                            if num_before_op > compare_num {
                                total += Program::backwards_recursive_find(
                                    &remaining_ops[1..],
                                    num_before_op,
                                );
                            }

                            if acc <= compare_num {
                                total +=
                                    Program::backwards_recursive_find(&remaining_ops[1..], acc);
                            }

                            total
                        }
                        &Comp::lt(compare_num) => {
                            let mut total = 0;
                            if num_before_op < compare_num {
                                total += Program::backwards_recursive_find(
                                    &remaining_ops[1..],
                                    num_before_op,
                                );
                            }

                            if acc >= compare_num {
                                total +=
                                    Program::backwards_recursive_find(&remaining_ops[1..], acc);
                            }

                            total
                        }
                    },
                    None => Program::backwards_recursive_find(&remaining_ops[1..], num_before_op),
                };

                total
            }

            None => {
                dbg!(acc);
                1
            }
        }
    }

    fn range_find(self) -> u64 {
        // We start going forward with a full range from i64 min to i64 max and as we hit conditions where we would apply the op,
        // we split the range and only apply the operation to one of the ranges
        // this seems to result in a lot of duplicate ranges, so when we deduplicate the ranges, it doesn't blow out of proportions
        // and we can just keep a running count of them

        // inclusive range, i64::MIN..=i64::MAX
        let mut ranges = vec![Range::new(i64::MIN, i64::MAX)];

        for Instruction {
            cond: condition,
            acc_op,
        } in self.instructions
        {
            match condition {
                Some(cond) => {
                    //println!("{}", ranges.len());
                    let mut new_ranges = Vec::with_capacity(ranges.capacity());

                    //for range in &ranges {
                    //    // sanity check
                    //    assert!(range.0 <= range.1);
                    //}

                    match cond {
                        Comp::gt(split_num) => {
                            for range in ranges {
                                if (range.0..range.1).contains(&split_num) {
                                    let count = range.2;
                                    let (r1, r2) = (
                                        Range(range.0, split_num, count),
                                        Range(split_num + 1, range.1, count),
                                    );

                                    new_ranges.push(r1);
                                    new_ranges.push(r2);
                                } else {
                                    new_ranges.push(range);
                                }
                            }
                        }

                        Comp::lt(split_num) => {
                            for range in ranges {
                                if ((range.0 + 1)..=range.1).contains(&split_num) {
                                    let count = range.2;
                                    let (r1, r2) = (
                                        Range(range.0, split_num - 1, count),
                                        Range(split_num, range.1, count),
                                    );

                                    new_ranges.push(r1);
                                    new_ranges.push(r2);
                                } else {
                                    new_ranges.push(range);
                                }
                            }
                        }
                    };

                    // pretty much all the ranges start to overlap and become the same as the operations go on
                    // so we can reduce the memory and calculation footprint by alot when we just reduce sum them to a count
                    new_ranges.sort_unstable_by_key(|r| (r.0, r.1));

                    new_ranges.dedup_by(|next, kept| {
                        let same = next.0 == kept.0 && next.1 == kept.1;
                        if same {
                            kept.2 += next.2;
                        }
                        same
                    });
                    ranges = new_ranges;
                    //for range in &ranges {
                    //    // sanity check
                    //    assert!(range.0 <= range.1);
                    //}

                    match cond {
                        Comp::gt(num) => {
                            for range in ranges.iter_mut() {
                                if range.0 > num {
                                    range.apply_op(acc_op);
                                }
                            }
                        }
                        Comp::lt(num) => {
                            for range in ranges.iter_mut() {
                                if range.1 < num {
                                    range.apply_op(acc_op);
                                }
                            }
                        }
                    }
                }

                None => {
                    for range in ranges.iter_mut() {
                        range.apply_op(acc_op);
                    }
                }
            }
        }

        ranges
            .into_iter()
            .filter(|r| (r.0..=r.1).contains(&2026))
            .map(|Range(_, _, count)| count)
            .sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Range(i64, i64, u64);
impl Range {
    fn new(num1: i64, num2: i64) -> Self {
        Range(num1, num2, 1)
    }
    fn apply_op(&mut self, op: NumAccOrder) {
        (self.0, self.1) = match op {
            AccFirst(Op::pos, num) => (self.0.saturating_add(num), self.1.saturating_add(num)),
            AccFirst(Op::neg, num) => (self.0.saturating_sub(num), self.1.saturating_sub(num)),
            AccLast(num, Op::pos) => (num.saturating_add(self.0), num.saturating_add(self.1)),
            AccLast(num, Op::neg) => (num.saturating_sub(self.0), num.saturating_sub(self.1)),
        };

        if self.0 > self.1 {
            (self.0, self.1) = (self.1, self.0);
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Comp {
    gt(i64),
    lt(i64),
}

#[derive(Debug, Clone, Copy)]
enum Op {
    neg,
    pos,
}
#[derive(Debug, Clone, Copy)]
enum NumAccOrder {
    AccFirst(Op, i64),
    AccLast(i64, Op),
}
#[derive(Debug, Clone, Copy)]
struct Instruction {
    cond: Option<Comp>,
    acc_op: NumAccOrder,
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
    assert_eq!(example_1, 3545);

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
    assert_eq!(example_2, 40);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> i64 {
    let parsed = parse_input(input);
    parsed.run_program()
}

fn solution_2(input: &[String]) -> u64 {
    let parsed: Program = parse_input(input);
    parsed.find_2026_numbers()
}

fn parse_input(input: &[String]) -> Program {
    Program::parse_input(input)
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

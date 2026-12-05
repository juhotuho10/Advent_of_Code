/*
part 1:
we have a microwave that we need to input instructions into with buttons
we have available buttons that do different things
A = any number
B = any number

[A] button appends a to the display
[*A] multiplies to current display value with A
[/A] divides the current display value with A rounded down
[A->B] replaces all A with B in the display
[oct] replaces the diplayed value with octal base 8 representation
[bksp] removes the rightmost digit of the displayd value

The display shows 0 when empty

We have to figure out each number that we can reach with at most 3 button presses
for example buttons:
[9] [*9] [/2] [1->9] [oct] [bksp]

can reach numbers
0: (no buttons pushed)
1:   [9][oct][bksp]
2:   [9][/2][/2]
4:   [9][/2]
5:   [9][oct][/2]
8:   [9][*9][bksp]
9:   [9]
11:  [9][oct]
13:  [9][oct][oct]
36:  [9][/2][*9]
40:  [9][*9][/2]
49:  [9][9][/2]
81:  [9][*9]
89:  [9][*9][1->9]
99:  [9][9]
119: [9][oct][9]
121: [9][*9][oct]
143: [9][9][oct]
729: [9][*9][*9]
819: [9][*9][9]
891: [9][9][*9]
999: [9][9][9]

and the answer is a sum of these numbers so 4268


part 2:

we want to know every number that is possible to make on the microwave with any number of presses
but with at most 4 digits being possible
so if a button would cause the screen to display more than 4 digits, then the button does nothing

the first example would get us 35332647 as a sum of all possible numbers


*/

use std::{
    collections::{HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
    str::FromStr,
    time::Instant,
};

use numtoa::NumToA;

trait ToChar {
    fn to_char(self) -> char;
}

impl ToChar for u8 {
    fn to_char(self) -> char {
        char::from(b'0' + self)
    }
}

use arrayvec::ArrayString;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Display(ArrayString<8>);

impl Display {
    fn new() -> Self {
        Display(ArrayString::<8>::new())
    }
    fn to_num(self) -> u32 {
        if self.0.is_empty() {
            0
        } else {
            self.0.parse::<u32>().unwrap()
        }
    }

    fn from_num(num: u32) -> Display {
        let mut buf = itoa::Buffer::new();
        let s: &str = buf.format(num);

        Display(ArrayString::<8>::from_str(s).unwrap())
    }

    fn do_op(mut self, operation: Ops) -> Option<Self> {
        if self.0.is_empty() && !matches!(operation, Ops::Append(_) | Ops::Replace(_, _)) {
            // avoid no-op operations
            return Some(self);
        }
        let new_self = match operation {
            Ops::Append(num) => {
                self.0.push(num.to_char());
                self
            }
            Ops::Mul(num) => Display::from_num(self.to_num() * (num as u32)),
            Ops::Div(num) => Display::from_num(self.to_num() / (num as u32)),
            Ops::Replace(num_1, num_2) => {
                let mut new_string = ArrayString::<8>::new();
                let num_1_char = num_1.to_char();
                let num_2_char = num_2.to_char();
                if self.0.is_empty() {
                    self.0.push('0');
                }
                for c in self.0.chars() {
                    if c == num_1_char {
                        new_string.push(num_2_char);
                    } else {
                        new_string.push(c);
                    }
                }
                self.0 = new_string;
                self
            }
            Ops::Oct => {
                let mut buf = [0u8; 16];
                let digits = self.to_num().numtoa(8, &mut buf);

                Display(ArrayString::<8>::from_str(core::str::from_utf8(digits).unwrap()).unwrap())
            }
            Ops::Bksp => {
                let end = self.0.len() - 1;
                self.0.remove(end);
                self
            }
        };

        if new_self.0.len() > 4 {
            None
        } else {
            Some(new_self)
        }
    }

    fn do_all_ops(
        self,
        state_cache: &mut HashSet<(Ops, Display)>,
        cache: &mut HashSet<u32>,
        possible_ops: &[Ops],
        starting_depth: Option<u8>,
    ) {
        let mut ops_to_check = VecDeque::with_capacity(10000);
        ops_to_check.push_back((self, Ops::Bksp, starting_depth));

        while let Some((display, new_op, curr_depth)) = ops_to_check.pop_front() {
            if !state_cache.insert((new_op, display)) {
                continue;
            }

            //dbg!(new_op, self.0);

            let Some(new_self) = display.do_op(new_op) else {
                //println!("over 4 nums");
                continue;
            };

            cache.insert(new_self.to_num());

            if let Some(0) = curr_depth {
                //println!("reached depth limit");
                continue;
            }

            for op in possible_ops {
                ops_to_check.push_back((new_self.clone(), *op, curr_depth.map(|x| x - 1)));
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Ops {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl Ops {
    fn from_str(str: &str) -> Self {
        let str = str.strip_circumfix("[", "]").unwrap();

        match str {
            "bksp" => Ops::Bksp,
            "oct" => Ops::Oct,
            _ => {
                if let Ok(num) = str.parse::<u8>() {
                    Ops::Append(num)
                } else if str.starts_with("*") {
                    Ops::Mul(str[1..].parse::<u8>().unwrap())
                } else if str.starts_with("/") {
                    Ops::Div(str[1..].parse::<u8>().unwrap())
                } else {
                    let end_idx = str.len() - 1;
                    let from_num = str[..1].parse::<u8>().unwrap();
                    let to_num = str[end_idx..].parse::<u8>().unwrap();

                    Ops::Replace(from_num, to_num)
                }
            }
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
    assert_eq!(example_1, 4268);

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
    assert_eq!(example_2, 35332647);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let parsed_ops: Vec<Ops> = parse_input(input);

    let mut num_cache: HashSet<u32> = HashSet::new();

    let mut state_cache: HashSet<(Ops, Display)> = HashSet::new();

    let new_display = Display::new();
    new_display.do_all_ops(&mut state_cache, &mut num_cache, &parsed_ops, Some(3));

    num_cache.into_iter().sum::<u32>() as u64
}

fn solution_2(input: &[String]) -> u64 {
    let parsed_ops: Vec<Ops> = parse_input(input);

    let mut num_cache: HashSet<u32> = HashSet::new();
    let mut state_cache: HashSet<(Ops, Display)> = HashSet::new();

    let new_display = Display::new();
    new_display.do_all_ops(&mut state_cache, &mut num_cache, &parsed_ops, None);

    num_cache.into_iter().sum::<u32>() as u64
}

fn parse_input(input: &[String]) -> Vec<Ops> {
    let ops_strs: Vec<&str> = input[0].split_whitespace().collect();
    ops_strs.into_iter().map(Ops::from_str).collect()
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

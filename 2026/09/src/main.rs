/*
part 1:
Our icecream machine is broken, to fix it we get a board of wires. Every tile is either wire, empty or obstructed.
We need to replace the empty spots with eires in a way that connects the wires to eachother.
Wires cannot connect to obstructions or to walls and we have to fill each empty spot.
Each trace takes a certain amount of microseconds to print with position also affecting the print time.
We need to find the traces that have only 1 possible solution and after those are all filled out, we need to calcualte the combined trace cost

part 2:
We now need to figure out the traces that are not obvious and the board should be a single connected circuit, so it cannot be many differnet ones


*/

use std::{
    fmt::{self, Write},
    fs::File,
    io::{BufRead, BufReader},
    ops::{BitAnd, BitOr, BitXor},
    time::Instant,
};

use ahash::{AHashMap, AHashSet};
use arrayvec::ArrayVec;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Coord {
    x: u8,
    y: u8,
}
impl Coord {
    fn cost(&self) -> u32 {
        1 + self.y as u32 + 1000 * self.x as u32
    }
    fn surrounding(&self) -> [Coord; 4] {
        let up = Coord {
            x: self.x,
            y: self.y - 1,
        };
        let right = Coord {
            x: self.x + 1,
            y: self.y,
        };
        let down = Coord {
            x: self.x,
            y: self.y + 1,
        };
        let left = Coord {
            x: self.x - 1,
            y: self.y,
        };

        [up, right, down, left]
    }
    fn apply_diff(self, diff: (i8, i8)) -> Self {
        Coord {
            x: (self.x as i8 + diff.0) as u8,
            y: (self.y as i8 + diff.1) as u8,
        }
    }
}

// Use bitflags to represent directions
// Credit to Andreasnl who I stole this idea from,
#[repr(u8)]
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Dir {
    Up = 0b1000,
    Right = 0b0100,
    Down = 0b0010,
    Left = 0b0001,
}

impl Dir {
    fn coord_diff(self) -> (i8, i8) {
        match self {
            Dir::Up => (0, -1),
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
        }
    }

    fn from_diff(diff: (i8, i8)) -> Self {
        match diff {
            (0, -1) => Dir::Up,
            (1, 0) => Dir::Right,
            (0, 1) => Dir::Down,
            (-1, 0) => Dir::Left,
            _ => unreachable!(),
        }
    }

    fn opposite(self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Right => Dir::Left,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
        }
    }

    const fn or(self, other: Self) -> u8 {
        self as u8 | other as u8
    }
}

impl From<u8> for Dir {
    fn from(value: u8) -> Self {
        match value {
            0b1000 => Dir::Up,
            0b0100 => Dir::Right,
            0b0010 => Dir::Down,
            0b0001 => Dir::Left,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Spot {
    OBS,
    DOT(ArrayVec<Point, 6>),
    Known(Point),
}

impl Spot {
    fn from_char(c: char) -> Self {
        match c {
            '.' => Self::DOT(ArrayVec::from([
                Point::UD,
                Point::LR,
                Point::DR,
                Point::LD,
                Point::UR,
                Point::LU,
            ])),
            '#' => Self::OBS,
            '|' => Self::Known(Point::UD),
            '-' => Self::Known(Point::LR),
            'F' => Self::Known(Point::DR),
            '7' => Self::Known(Point::LD),
            'L' => Self::Known(Point::UR),
            'J' => Self::Known(Point::LU),
            _ => unreachable!(),
        }
    }

    fn to_char(&self) -> char {
        match self {
            Self::OBS => '#',
            Self::DOT(_) => '.',
            Self::Known(point) => point.to_char(),
        }
    }
}

// Up    = 0b1000,
// Right = 0b0100,
// Down  = 0b0010,
// Left  = 0b0001,
#[repr(u8)]
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Point {
    UD = Dir::Up.or(Dir::Down),
    LR = Dir::Left.or(Dir::Right),
    DR = Dir::Down.or(Dir::Right),
    LD = Dir::Left.or(Dir::Down),
    UR = Dir::Up.or(Dir::Right),
    LU = Dir::Up.or(Dir::Left),
}

impl Point {
    fn to_char(&self) -> char {
        match self {
            Self::UD => '│',
            Self::LR => '─',
            Self::DR => '┌',
            Self::LD => '┐',
            Self::UR => '└',
            Self::LU => '┘',
        }
    }

    fn is_up(self) -> bool {
        self & Dir::Up
    }
    fn is_right(self) -> bool {
        self & Dir::Right
    }
    fn is_down(self) -> bool {
        self & Dir::Down
    }
    fn is_left(self) -> bool {
        self & Dir::Left
    }

    fn cost(&self) -> u8 {
        match self {
            Point::UD => 2,
            Point::LR => 3,
            Point::DR => 5,
            Point::LD => 7,
            Point::UR => 11,
            Point::LU => 13,
        }
    }
}

trait FaceEachOther<Rhs> {
    fn face_each_other(self, rhs: Rhs) -> bool;
}

macro_rules! impl_mask_ops {
    // operations for making bit handling a little easier
    // we can add directions together dir::up | dir::down == Point::UD
    // we can check directions Point::UD & dir::down == dir::down
    // and get opposite directions Point::UD ^ dir::down == dir::up
    ($($lhs:ty, $rhs:ty;)*) => {
        $(
            impl BitOr<$rhs> for $lhs {
                type Output = u8;
                fn bitor(self, rhs: $rhs) -> u8 {
                    self as u8 | rhs as u8
                }
            }

            impl BitAnd<$rhs> for $lhs {
                type Output = bool;
                fn bitand(self, rhs: $rhs) -> bool {
                    self as u8 & rhs as u8 != 0
                }
            }

            impl BitXor<$rhs> for $lhs {
                type Output = u8;
                fn bitxor(self, rhs: $rhs) -> u8 {
                    self as u8 ^ rhs as u8
                }
            }

            impl FaceEachOther<$rhs> for $lhs {
                fn face_each_other(self, rhs: $rhs) -> bool {
                    self & rhs
                }
            }
        )*
    };
}

impl_mask_ops! {
    Dir, Dir;
    Dir, Point;
    Point, Dir;
    Point, Point;
}

#[derive(Debug, Clone)]
struct Grid {
    board: Vec<Vec<Spot>>,
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.board {
            for point in row {
                f.write_char(point.to_char())?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}

impl Grid {
    fn get(&self, coord: &Coord) -> Option<Spot> {
        self.board
            .get(coord.y as usize)
            .map(|row| row.get(coord.x as usize))
            .flatten()
            .cloned()
    }

    fn get_mut(&mut self, coord: &Coord) -> Option<&mut Spot> {
        self.board
            .get_mut(coord.y as usize)
            .map(|row| row.get_mut(coord.x as usize))
            .flatten()
    }

    fn display_window(&self, center: Coord) -> String {
        let mut out = String::new();
        for dy in -6i8..=6 {
            for dx in -6i8..=6 {
                let x = center.x as i16 + dx as i16;
                let y = center.y as i16 + dy as i16;
                let c = if !(0..=u8::MAX as i16).contains(&x) || !(0..=u8::MAX as i16).contains(&y)
                {
                    ' '
                } else {
                    self.get(&Coord {
                        x: x as u8,
                        y: y as u8,
                    })
                    .map(|spot| spot.to_char())
                    .unwrap_or(' ')
                };
                out.push(c);
            }
            out.push('\n');
        }
        out
    }

    fn coord_cost(&self, coord: &Coord) -> u32 {
        match self.get(coord) {
            None => 0,
            Some(Spot::OBS) => 0,
            Some(Spot::DOT(_)) => 0,
            Some(Spot::Known(point)) => point.cost() as u32 * coord.cost(),
        }
    }

    fn full_cost(&self) -> u64 {
        let max_row = self.board.len() as u8;
        let max_col = self.board[0].len() as u8;
        let mut cost: u64 = 0;
        for row_i in 0..max_row {
            for col_i in 0..max_col {
                let current_coord = Coord { x: col_i, y: row_i };
                cost += self.coord_cost(&current_coord) as u64;
            }
        }

        cost
    }

    fn is_end_of_pipe(&self, coord: &Coord, return_invard: bool) -> Option<(Coord, Dir)> {
        // None means not end of pipe
        // Some means which end of pipe
        let current_pipe = self.get(coord).unwrap();
        match current_pipe {
            Spot::OBS | Spot::DOT(_) => None,
            Spot::Known(point) => {
                let (diff_1, diff_2) = match point {
                    Point::UD => ((0, -1), (0, 1)),
                    Point::LR => ((-1, 0), (1, 0)),
                    Point::DR => ((0, 1), (1, 0)),
                    Point::LD => ((-1, 0), (0, 1)),
                    Point::UR => ((0, -1), (1, 0)),
                    Point::LU => ((-1, 0), (0, -1)),
                };

                let (x_diff_1, y_diff_1) = diff_1;
                let (x_diff_2, y_diff_2) = diff_2;

                let next_1 = Coord {
                    x: (coord.x as i8 + x_diff_1) as u8,
                    y: (coord.y as i8 + y_diff_1) as u8,
                };
                let next_2 = Coord {
                    x: (coord.x as i8 + x_diff_2) as u8,
                    y: (coord.y as i8 + y_diff_2) as u8,
                };

                if matches!(self.get(&next_1), Some(Spot::DOT(_))) {
                    if return_invard {
                        return Some((next_2, Dir::from_diff(diff_2)));
                    } else {
                        return Some((next_1, Dir::from_diff(diff_1)));
                    }
                } else if matches!(self.get(&next_2), Some(Spot::DOT(_))) {
                    if return_invard {
                        return Some((next_1, Dir::from_diff(diff_1)));
                    } else {
                        return Some((next_2, Dir::from_diff(diff_2)));
                    }
                }
                None
            }
        }
    }

    fn assign_id_to_pipes(&self, dot_set: &AHashSet<Coord>) -> AHashMap<Coord, Coord> {
        // We don't want cycles in the pípes when we connect them, a good way to do this is to first ID each pipe segment uniquely
        // and make sure that we don't connect any pipe segment to it's own ID, this works up until we connec the last piece to itself to connect the whole trip
        // numbering every pipe individually would be pretty annoying, so we just ID each end of the pipe for convenience
        // when pipes are connected, we make sure that it inherets the ID

        let mut pipe_id: AHashMap<Coord, Coord> = AHashMap::new();
        let dirs = ArrayVec::from([Dir::Up, Dir::Left, Dir::Down, Dir::Right]);

        for dot_coord in dot_set {
            let Some(Spot::DOT(possible_dirs)) = self.get(dot_coord) else {
                unreachable!()
            };
            let mut curr_dirs = dirs.clone();

            curr_dirs.retain(|d| possible_dirs.iter().any(|p| p.face_each_other(*d)));

            let possible_pipe_coords: ArrayVec<(Coord, Dir), 4> = curr_dirs
                .into_iter()
                .map(|d| (dot_coord.apply_diff(d.coord_diff()), d))
                .collect();

            for (mut current_coord, into_pipe_dir) in possible_pipe_coords {
                if !matches!(self.get(&current_coord), Some(Spot::Known(_))) {
                    continue;
                }

                // found first end of pipe here
                //
                // follow pipe until the end of where it leads
                // we know which way is the end of the pipe and we go the opposite end
                // and just follow path that is opposite of where we came from at each step
                let origin_coord = current_coord;

                let mut prev_coord: Coord = current_coord;
                let mut from_dir = into_pipe_dir.opposite();

                loop {
                    match self.get(&current_coord).unwrap() {
                        Spot::DOT(_) => {
                            // Here is the end of the other pipe
                            pipe_id.insert(prev_coord, origin_coord);
                            pipe_id.insert(origin_coord, prev_coord);
                            break;
                        }
                        Spot::Known(point) => {
                            // figure out the next place to go to
                            let next_dir = Dir::from(point ^ from_dir);

                            let next_coord_diff = next_dir.coord_diff();
                            prev_coord = current_coord;
                            current_coord = current_coord.apply_diff(next_coord_diff);
                            from_dir = next_dir.opposite();
                        }
                        Spot::OBS => unreachable!(),
                    }
                }
            }
        }

        pipe_id
    }

    fn solve_obvious(&mut self, dot_set: &mut AHashSet<Coord>) -> bool {
        let mut found_constraint = true;
        let mut changed = false;

        let mut coords_to_remove: ArrayVec<Coord, 10_000> = ArrayVec::new();

        while found_constraint {
            found_constraint = false;
            for current_coord in dot_set.iter() {
                let Some(Spot::DOT(mut possible_dirs)) = self.get(&current_coord) else {
                    unreachable!("should be a dot");
                };

                self.propagate_wall_constraint(&current_coord, &mut possible_dirs);

                let point = self.get_mut(&current_coord).unwrap();
                if possible_dirs.len() == 1 {
                    coords_to_remove.push(*current_coord);
                    *point = Spot::Known(possible_dirs[0]);
                    found_constraint = true;
                    changed = true;
                } else {
                    assert!(matches!(point, Spot::DOT(_)));
                    *point = Spot::DOT(possible_dirs);
                }
            }

            for c in &coords_to_remove {
                dot_set.remove(c);
            }
            coords_to_remove.clear();
        }
        changed
    }

    fn propagate_wall_constraint(
        &self,
        current_coord: &Coord,
        possible_dirs: &mut ArrayVec<Point, 6>,
    ) {
        // We cannot connect to a wall and if we have an open pipe pointing towards us in the next box
        // we have to connect to that
        let [up, right, down, left] = current_coord.surrounding();
        match self.get(&up) {
            None | Some(Spot::OBS) => possible_dirs.retain(|p| !p.is_up()),
            Some(Spot::DOT(_)) => (), // pass
            Some(Spot::Known(above_point)) => {
                if above_point.is_down() {
                    possible_dirs.retain(|p| p.is_up());
                } else {
                    possible_dirs.retain(|p| !p.is_up());
                }
            }
        }

        match self.get(&right) {
            None | Some(Spot::OBS) => possible_dirs.retain(|p| !p.is_right()),
            Some(Spot::DOT(_)) => (), // pass
            Some(Spot::Known(right_point)) => {
                if right_point.is_left() {
                    possible_dirs.retain(|p| p.is_right());
                } else {
                    possible_dirs.retain(|p| !p.is_right());
                }
            }
        }

        match self.get(&down) {
            None | Some(Spot::OBS) => possible_dirs.retain(|p| !p.is_down()),
            Some(Spot::DOT(_)) => (), // pass
            Some(Spot::Known(below_point)) => {
                if below_point.is_up() {
                    possible_dirs.retain(|p| p.is_down());
                } else {
                    possible_dirs.retain(|p| !p.is_down());
                }
            }
        }

        match self.get(&left) {
            None | Some(Spot::OBS) => possible_dirs.retain(|p| !p.is_left()),
            Some(Spot::DOT(_)) => (), // pass
            Some(Spot::Known(left_point)) => {
                if left_point.is_right() {
                    possible_dirs.retain(|p| p.is_left());
                } else {
                    possible_dirs.retain(|p| !p.is_left());
                }
            }
        }
        assert!(!possible_dirs.is_empty());
    }

    fn propagate_connection_to_self_contraint(&mut self, pipe_connections: AHashMap<Coord, Coord>) {
        fn next_next_diff(dir: Dir) -> [((i8, i8), Dir); 3] {
            // diff and where the pipe in the diff needs to be facing
            // in order to connect
            match dir {
                Dir::Up => [
                    ((-1, -1), Dir::Right),
                    ((0, -2), Dir::Down),
                    ((1, -1), Dir::Left),
                ],
                Dir::Right => [((1, -1), Dir::Down), ((2, 0), Dir::Left), ((1, 1), Dir::Up)],
                Dir::Down => [
                    ((-1, 1), Dir::Right),
                    ((0, 2), Dir::Up),
                    ((1, 1), Dir::Left),
                ],
                Dir::Left => [
                    ((-1, -1), Dir::Down),
                    ((-2, 0), Dir::Right),
                    ((-1, 1), Dir::Up),
                ],
            }
        }
        for (end_1, end_2) in pipe_connections {
            let mut dirs = ArrayVec::from([Dir::Up, Dir::Left, Dir::Down, Dir::Right]);

            let (out_coord, out_dir) = self.is_end_of_pipe(&end_1, false).unwrap();
            let Spot::DOT(possible_dirs) = self.get(&out_coord).unwrap() else {
                unreachable!()
            };

            let in_to_pipe_dir = out_dir.opposite();

            // Only check dirs that are not inward to the pipe since we want to check where the pipe can connect to
            // and dirs that are available for connection
            dirs.retain(|d| {
                possible_dirs.iter().any(|p| p.face_each_other(*d)) && *d != in_to_pipe_dir
            });

            // possible dirs that we can go
            // check the next block from each dir,
            // then check the surrounding 3 blocks, if any of the 3 blocks is end_2
            // then we come back and remove that dir from possible dirs in the starting block

            for d in &dirs {
                // we are at next block
                let next_next_diff = next_next_diff(*d);
                for (diff, facing_dir) in next_next_diff {
                    let next_next_coord = out_coord.apply_diff(diff);
                    if next_next_coord == end_2
                    /* and end_2 pipe facing the next_next_coord */
                    {
                        // we are next to the end of the pipe, and we would connect to it if we went to direction d
                        // this means that we have to remove direction d from the possible ways we can go in the
                        // original map
                        // We must check that the end2 pipe is facing towards the next_next_coord so that it's ready to connect there
                        // if the pipe isnt facing towards it, then it isnt harmful for us to go to that spot, so we dont have to delete the point from possible dirs
                        // only if the end_2 pipe is facing the next_next_coord

                        let Spot::Known(point) = self.get(&end_2).unwrap() else {
                            unreachable!()
                        };

                        let point_facing_the_coord = point.face_each_other(facing_dir);
                        if point_facing_the_coord {
                            let Spot::DOT(possible_dirs) = self.get_mut(&out_coord).unwrap() else {
                                unreachable!()
                            };

                            possible_dirs.retain(|p_d| !(p_d.face_each_other(*d)));
                        }
                    }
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
    assert_eq!(example_1, 1853455);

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
    assert_eq!(example_2, 2663193);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let (mut grid, mut dot_set) = parse_input(input);

    grid.solve_obvious(&mut dot_set);

    grid.full_cost()
}

fn solution_2(input: &[String]) -> u64 {
    // TODO 4: maybe a hashset with cheap iteration and cheap removal?? (vec hashset combo)
    // TODO 5: maybe a single flat vec for all the points instead of vec<vec>
    // TODO 6: experiment with having multiple arrays, instead of one array of pipes / points

    // like this:
    // 0_1_0_1 # |
    // 1_0_1_0 # -
    // 1_1_0_0 # F
    // 0_1_1_0 # 7
    // 1_0_0_1 # L
    // 0_0_1_1 # J
    // 1_1_1_1 # .
    // Credit to Andreasnl who I stole this idea from,

    let (mut grid, mut dot_set) = parse_input(input);

    grid.solve_obvious(&mut dot_set);

    let mut changed = true;
    while changed {
        let pipe_connections = grid.assign_id_to_pipes(&dot_set);

        grid.propagate_connection_to_self_contraint(pipe_connections);

        changed = grid.solve_obvious(&mut dot_set);
    }

    grid.full_cost()
}

fn parse_input(input: &[String]) -> (Grid, AHashSet<Coord>) {
    let mut grid_vec: Vec<Vec<Spot>> = Vec::with_capacity(140);
    let mut dots_set: AHashSet<Coord> = AHashSet::with_capacity(15_000);

    for (row_i, row) in input.iter().enumerate() {
        let mut row_vec = Vec::with_capacity(140);
        for (col_i, c) in row.char_indices() {
            let point = Spot::from_char(c);
            if matches!(point, Spot::DOT(_)) {
                dots_set.insert(Coord {
                    x: col_i as u8,
                    y: row_i as u8,
                });
            }
            row_vec.push(point);
        }
        grid_vec.push(row_vec);
    }

    (Grid { board: grid_vec }, dots_set)
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

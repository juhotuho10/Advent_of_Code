/*
part 1:
We are harvesting crystals with robots that are shielded from eachother. We need to help robots navigating to safety and have it be optimal.
the areas consist of paths ´.´, crystals ´#´, robots ´@´ and shelters ´S´

find the fewest number of instructions to get the robots to shelters
the answer is multiplied total of optimal instruction for each shelter

part 2:

we are actually moving the robots as a group, not individually, so every instruction applies to each robot in a group at the same time

*/

use arrayvec::ArrayVec;

use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

use ahash::AHashMap;

fn main() {
    let my_input = read_file("my_input.txt");

    part_1(&my_input);
    part_2(&my_input);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    fn from_char(c: char) -> Self {
        match c {
            '.' => Tile::Path,
            '#' => Tile::Crystal,
            '@' => Tile::Robot,
            'S' => Tile::Shelter,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Coord {
    x: u8,
    y: u8,
}
impl Coord {
    fn apply_diff(&self, diff: (i8, i8)) -> Self {
        Coord {
            x: (self.x as i8 + diff.0) as u8,
            y: (self.y as i8 + diff.1) as u8,
        }
    }
}

#[derive(Debug, Clone)]
struct Shelter {
    tiles: Vec<Vec<(Tile, u8)>>,
    robot_starts: ArrayVec<Coord, 16>,
    shelters: Vec<Coord>,
}

impl Shelter {
    fn get_tile(&self, Coord { x, y }: Coord) -> (Tile, u8) {
        self.tiles[y as usize][x as usize]
    }

    fn get_mut_tile(&mut self, Coord { x, y }: Coord) -> &mut (Tile, u8) {
        self.tiles
            .get_mut(y as usize)
            .unwrap()
            .get_mut(x as usize)
            .unwrap()
    }
    fn parse(input: &[String]) -> Self {
        let mut tiles = vec![];
        let mut robot_starts: ArrayVec<Coord, 16> = ArrayVec::new();
        let mut shelters = vec![];
        for (y, line) in input.iter().enumerate() {
            let mut row_tiles: Vec<(Tile, u8)> = vec![];
            for (x, c) in line.char_indices() {
                let new_tile = match c {
                    'S' => {
                        let coords = Coord {
                            x: x as u8,
                            y: y as u8,
                        };

                        shelters.push(coords);
                        Tile::Shelter
                    }
                    '@' => {
                        let coords = Coord {
                            x: x as u8,
                            y: y as u8,
                        };
                        robot_starts.push(coords);
                        Tile::Path
                    }
                    c => Tile::from_char(c),
                };

                row_tiles.push((new_tile, u8::MAX));
            }

            tiles.push(row_tiles);
        }

        assert_eq!(shelters.len(), robot_starts.len());
        Shelter {
            tiles,
            robot_starts,
            shelters,
        }
    }

    fn a_star(&self, start: Coord) -> u64 {
        let initial_estimate = self.get_tile(start).1 as u16;
        let mut queue: BinaryHeap<Reverse<((u16, u16), Coord)>> =
            BinaryHeap::from([Reverse(((initial_estimate, 0), start))]);
        let possible_dirs: [(i8, i8); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        let mut visited: AHashMap<Coord, u16> = AHashMap::from([(start, 0)]);

        while let Some(Reverse(((_, actual), coord))) = queue.pop() {
            for diff in possible_dirs {
                let new_coords: Coord = coord.apply_diff(diff);

                let new_actual = actual + 1;
                let (new_tile, estimate) = self.get_tile(new_coords);
                match new_tile {
                    Tile::Path => {
                        let new_estimate = estimate as u16;
                        let new_total = new_actual + new_estimate;

                        let old_cost = visited.entry(new_coords).or_insert(u16::MAX);
                        if new_actual < *old_cost {
                            *old_cost = new_actual;
                            queue.push(Reverse(((new_total, new_actual), new_coords)));
                        }
                    }
                    Tile::Crystal => {} //pass
                    Tile::Robot => unreachable!("robot"),
                    Tile::Shelter => return new_actual as u64,
                }
            }
        }

        unreachable!("no path found")
    }

    fn map_estimates(&mut self) {
        let mut queue: Vec<(Coord, u8)> = self.shelters.iter().cloned().map(|c| (c, 0)).collect();

        let possible_dirs: [(i8, i8); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

        while let Some((coord, cost)) = queue.pop() {
            let curr_tile = self.get_mut_tile(coord);
            if !matches!(curr_tile.0, Tile::Path | Tile::Shelter) || curr_tile.1 < cost {
                continue;
            }

            curr_tile.1 = cost;

            for dir in possible_dirs {
                let next_coord = coord.apply_diff(dir);
                queue.push((next_coord, cost + 1));
            }
        }
    }

    fn combined_a_star(self) -> u64 {
        let locations: ArrayVec<Coord, 16> = self.robot_starts.clone();
        let initial_estimate = locations.iter().map(|c| self.get_tile(*c).1).max().unwrap() as u16;
        let mut queue: BinaryHeap<Reverse<((u16, u16), ArrayVec<Coord, 16>)>> =
            BinaryHeap::with_capacity(10000);

        queue.push(Reverse(((initial_estimate, 0), locations.clone())));

        let possible_dirs: [(i8, i8); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        let mut visited: AHashMap<ArrayVec<Coord, 16>, u16> = AHashMap::from([(locations, 0)]);
        let mut curr_coords: ArrayVec<Coord, 16>;

        let mut possible_new_coords: ArrayVec<Coord, 16>;
        let mut new_tiles: ArrayVec<(Tile, u8), 16>;
        while let Some(Reverse(((_, actual), coords))) = queue.pop() {
            for diff in possible_dirs {
                curr_coords = coords.clone();

                {
                    possible_new_coords = curr_coords.iter().map(|c| c.apply_diff(diff)).collect();

                    for (c, n_c) in curr_coords.iter_mut().zip(possible_new_coords.iter()) {
                        match self.get_tile(*n_c).0 {
                            Tile::Path | Tile::Shelter => {
                                *c = *n_c;
                            }
                            Tile::Crystal => {} // pass, coords dont change if we walk to a wall
                            Tile::Robot => unreachable!(),
                        }
                    }
                }

                new_tiles = curr_coords.iter().map(|c| self.get_tile(*c)).collect();

                let new_actual = actual + 1;

                let new_estimate = new_tiles.iter().map(|(_, e)| *e).max().unwrap() as u16;

                let new_total = new_actual + new_estimate;

                match visited.get_mut(&curr_coords) {
                    Some(old_cost) => {
                        if *old_cost <= new_actual {
                            continue;
                        }

                        *old_cost = new_actual;
                    }
                    None => {
                        visited.insert(curr_coords.clone(), new_actual);
                    }
                }

                if new_tiles.iter().all(|(t, _)| *t == Tile::Shelter) {
                    return new_actual as u64;
                }

                queue.push(Reverse(((new_total, new_actual), curr_coords.clone())));
            }
        }

        unreachable!("no path found")
    }

    fn solve_robots(self) -> u64 {
        let mut total = 0;
        for start in self.robot_starts.iter() {
            total += self.a_star(*start);
        }

        total
    }
}

fn part_1(_my_input: &[String]) {
    let example_1 = read_file("example_1.txt");
    dbg!(&example_1);

    let example_1 = solution_1(&example_1);
    dbg!(&example_1);
    assert_eq!(example_1, 48384);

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
    assert_eq!(example_2, 11424);

    let start = Instant::now();
    let solution_2 = solution_2(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let parsed_shelters = parse_input(input);

    parsed_shelters
        .into_iter()
        .map(Shelter::solve_robots)
        .product()
}

fn solution_2(input: &[String]) -> u64 {
    let mut parsed_shelters = parse_input(input);
    for s in parsed_shelters.iter_mut() {
        s.map_estimates();
    }
    parsed_shelters
        .into_iter()
        .map(Shelter::combined_a_star)
        .product()
}

fn parse_input(input: &[String]) -> Vec<Shelter> {
    input
        .split(|line| line.is_empty())
        .filter(|chunk| !chunk.is_empty())
        .map(Shelter::parse)
        .collect()
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

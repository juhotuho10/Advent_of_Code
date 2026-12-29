/*
part 1:
We have a schematic of rooms. We can deploy rooms recursively or in a mundane way.
Recursive rooms are like templates that are filled with other rooms.
mundane rooms are made from walls and empty spaces with one opening in each outer wall.

we need to travel from the leftside of the workshop to the right side of the workshop, taking the fewest steps

The workshop is the room 'T' with recursive deployment
then we do another 8 recursion steps, and only after that we deploy the rooms in a mundane mode

and the answer is to find out the fastest way to go from left side of the room to the right side of the room
part 2:

finish all other days with 2 star answers
*/

use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

use ahash::AHashMap;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
    N,
    E,
    S,
    W,
}

impl Dir {
    const ALL: [Self; 4] = [Self::N, Self::E, Self::S, Self::W];

    fn opposite(self) -> Self {
        match self {
            Self::N => Self::S,
            Self::E => Self::W,
            Self::S => Self::N,
            Self::W => Self::E,
        }
    }

    fn delta(self) -> (isize, isize) {
        match self {
            Self::N => (0, -1),
            Self::E => (1, 0),
            Self::S => (0, 1),
            Self::W => (-1, 0),
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum DirCombo {
    NE,
    NS,
    NW,
    ES,
    EW,
    SW,
}

impl DirCombo {
    const ALL: [Self; 6] = [Self::NE, Self::NS, Self::NW, Self::ES, Self::EW, Self::SW];

    fn dirs(self) -> [Dir; 2] {
        match self {
            Self::NE => [Dir::N, Dir::E],
            Self::NS => [Dir::N, Dir::S],
            Self::NW => [Dir::N, Dir::W],
            Self::ES => [Dir::E, Dir::S],
            Self::EW => [Dir::E, Dir::W],
            Self::SW => [Dir::S, Dir::W],
        }
    }

    fn contains(self, dir: Dir) -> bool {
        match dir {
            Dir::N => self.is_north(),
            Dir::E => self.is_east(),
            Dir::S => self.is_south(),
            Dir::W => self.is_west(),
        }
    }

    fn is_north(self) -> bool {
        matches!(self, Self::NE | Self::NS | Self::NW)
    }

    fn is_east(self) -> bool {
        matches!(self, Self::NE | Self::ES | Self::EW)
    }

    fn is_south(self) -> bool {
        matches!(self, Self::NS | Self::ES | Self::SW)
    }

    fn is_west(self) -> bool {
        matches!(self, Self::NW | Self::EW | Self::SW)
    }

    fn other(self, dir: Dir) -> Dir {
        let [a, b] = self.dirs();
        if a == dir { b } else { a }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Floor {
    Wall,
    Empty,
}

impl Floor {
    fn from_char(c: char) -> Self {
        match c {
            '.' => Floor::Empty,
            '#' => Floor::Wall,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone)]
struct Room {
    id: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<Floor>>,
}

impl Room {
    fn solve_floor(&self, char_map: &mut AHashMap<(char, DirCombo), u64>) {
        let max = self.mundane.len() - 1;
        let mid = max / 2;

        let (n, e, s, w) = ((0, mid), (mid, max), (max, mid), (mid, 0));

        let searches = [
            (
                n,
                vec![(DirCombo::NE, e), (DirCombo::NS, s), (DirCombo::NW, w)],
            ),
            (e, vec![(DirCombo::ES, s), (DirCombo::EW, w)]),
            (s, vec![(DirCombo::SW, w)]),
        ];

        for (start, targets) in searches {
            let dists = self.floor_bfs(start);

            for (combo, end) in targets {
                if let Some(&dist) = dists.get(&end) {
                    char_map.insert((self.id, combo), dist);
                }
            }
        }
    }

    fn floor_bfs(&self, start: (usize, usize)) -> AHashMap<(usize, usize), u64> {
        let mut queue = vec![start];
        let mut dists = AHashMap::from([(start, 0)]);
        let mut head = 0;

        while head < queue.len() {
            let (r, c) = queue[head];
            head += 1;
            let next_dist = dists[&(r, c)] + 1;

            for next in [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ] {
                if self.is_open(next) && !dists.contains_key(&next) {
                    dists.insert(next, next_dist);
                    queue.push(next);
                }
            }
        }

        dists
    }

    fn is_open(&self, (r, c): (usize, usize)) -> bool {
        self.mundane
            .get(r)
            .and_then(|row| row.get(c))
            .is_some_and(|&tile| tile == Floor::Empty)
    }

    fn solve_recursion(
        &self,
        previous: &AHashMap<(char, DirCombo), u64>,
        new: &mut AHashMap<(char, DirCombo), u64>,
        pairs: &[DirCombo],
    ) -> Vec<DirCombo> {
        let entries = self.valid_entries(previous);
        let mut solved = Vec::new();

        for &pair in pairs {
            let [from, to] = pair.dirs();
            let from_entries = &entries[&from];
            if from_entries.is_empty() {
                continue;
            }

            if let Some(len) = self.astar(previous, from, to, from_entries) {
                new.insert((self.id, pair), len);
                solved.push(pair);
            }
        }

        solved
    }

    fn valid_entries(
        &self,
        costs: &AHashMap<(char, DirCombo), u64>,
    ) -> AHashMap<Dir, Vec<(isize, isize)>> {
        let (w, h) = (
            self.recursive[0].len() as isize,
            self.recursive.len() as isize,
        );
        let mut entries: AHashMap<Dir, Vec<(isize, isize)>> =
            Dir::ALL.into_iter().map(|dir| (dir, Vec::new())).collect();

        for from in Dir::ALL {
            let edge_len = match from {
                Dir::N | Dir::S => w,
                Dir::E | Dir::W => h,
            };
            for i in 0..edge_len {
                let (x, y) = match from {
                    Dir::N => (i, 0),
                    Dir::E => (w - 1, i),
                    Dir::S => (i, h - 1),
                    Dir::W => (0, i),
                };
                let tile = self.recursive[y as usize][x as usize];
                let can_enter = DirCombo::ALL
                    .into_iter()
                    .any(|pair| pair.contains(from) && costs.contains_key(&(tile, pair)));

                if can_enter {
                    entries.get_mut(&from).unwrap().push((x, y));
                }
            }
        }

        entries
    }

    fn astar(
        &self,
        costs: &AHashMap<(char, DirCombo), u64>,
        from: Dir,
        to: Dir,
        entries: &[(isize, isize)],
    ) -> Option<u64> {
        let (w, h) = (
            self.recursive[0].len() as isize,
            self.recursive.len() as isize,
        );
        let min_step = costs
            .iter()
            .filter(|((_, pair), _)| pair.contains(to))
            .map(|(_, &step)| step + 1)
            .min()?;
        let estimate = |x: isize, y: isize| {
            let distance = match to {
                Dir::N => y + 1,
                Dir::E => w - x,
                Dir::S => h - y,
                Dir::W => x + 1,
            };
            distance as u64 * min_step
        };
        let mut queue = BinaryHeap::new();
        let mut visited = AHashMap::new();

        for &(x, y) in entries {
            visited.insert(((x, y), from), 0);
            queue.push(Reverse((estimate(x, y), 0, (x, y), from)));
        }

        while let Some(Reverse((_, cost, (x, y), entry))) = queue.pop() {
            if x < 0 || x >= w || y < 0 || y >= h {
                return Some(cost - 1);
            }
            if cost > visited[&((x, y), entry)] {
                continue;
            }

            let tile = self.recursive[y as usize][x as usize];
            for pair in DirCombo::ALL {
                if !pair.contains(entry) {
                    continue;
                }
                let exit = pair.other(entry);
                let Some(&step) = costs.get(&(tile, pair)) else {
                    continue;
                };

                let (dx, dy) = exit.delta();
                let (nx, ny) = (x + dx, y + dy);
                let outside = nx < 0 || nx >= w || ny < 0 || ny >= h;
                if outside && exit != to {
                    continue;
                }

                let new_cost = cost + step + 1;
                let state = ((nx, ny), exit.opposite());
                let old_cost = visited.entry(state).or_insert(u64::MAX);
                if new_cost < *old_cost {
                    *old_cost = new_cost;
                    let priority = new_cost + estimate(nx, ny);
                    queue.push(Reverse((priority, new_cost, state.0, state.1)));
                }
            }
        }

        None
    }
}

fn main() {
    let my_input = read_file("my_input.txt");

    part_1(&my_input);
}

fn part_1(_my_input: &[String]) {
    let example_1 = read_file("example_1.txt");
    dbg!(&example_1);

    let example_1 = solution_1(&example_1);
    dbg!(&example_1);
    assert_eq!(example_1, 19472200);

    let start = Instant::now();
    let solution_1 = solution_1(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 1: {elapsed}µs");
    dbg!(solution_1);
}

fn solution_1(input: &[String]) -> u64 {
    let parsed: AHashMap<char, Room> = parse_input(input);
    let mut recursive_map: AHashMap<(char, DirCombo), u64> = AHashMap::new();
    for room in parsed.values() {
        room.solve_floor(&mut recursive_map);
    }

    let expansion_count = 8;

    let mut recursive_dists = vec![recursive_map];
    let mut possible_dirs: AHashMap<char, Vec<DirCombo>> = AHashMap::new();

    for i in 0..=expansion_count {
        let mut new_recursion: AHashMap<(char, DirCombo), u64> = AHashMap::new();

        for room in parsed.values() {
            if let Some(expected) = possible_dirs.get(&room.id) {
                room.solve_recursion(&recursive_dists[i], &mut new_recursion, expected);
            } else {
                let solved =
                    room.solve_recursion(&recursive_dists[i], &mut new_recursion, &DirCombo::ALL);
                possible_dirs.insert(room.id, solved);
            }
        }

        recursive_dists.push(new_recursion);
    }

    *recursive_dists
        .last()
        .unwrap()
        .get(&('T', DirCombo::EW))
        .unwrap()
}

fn parse_input(input: &[String]) -> AHashMap<char, Room> {
    let mut input_iter = input.iter();
    let mut room_map = AHashMap::new();
    while let Some(room_name_str) = input_iter.next() {
        if room_name_str.is_empty() {
            continue;
        }
        let remaining: &str = room_name_str.trim_prefix("Room \"");
        let room_char = remaining.chars().next().unwrap();

        input_iter.next();
        let mut recursive = vec![];
        while let Some(next_line) = input_iter.next() {
            if next_line.is_empty() {
                break;
            }

            let next_line: Vec<char> = next_line.chars().collect();
            recursive.push(next_line);
        }

        let mut mundane = vec![];
        while let Some(next_line) = input_iter.next() {
            if next_line.is_empty() {
                break;
            }

            let next_line: Vec<Floor> = next_line.chars().map(Floor::from_char).collect();
            mundane.push(next_line);
        }

        let room = Room {
            id: room_char,
            recursive,
            mundane,
        };

        room_map.insert(room_char, room);
    }
    room_map
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

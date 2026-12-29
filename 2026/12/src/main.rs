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
use arrayvec::ArrayVec;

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

    fn delta(self) -> (i8, i8) {
        match self {
            Self::N => (0, -1),
            Self::E => (1, 0),
            Self::S => (0, 1),
            Self::W => (-1, 0),
        }
    }
}

fn coord_to_index(x: i8, y: i8, stride: usize) -> usize {
    (y + 1) as usize * stride + (x + 1) as usize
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
        new: &mut AHashMap<(char, DirCombo), u64>,
        pairs: &[DirCombo],
        entries: &AHashMap<Dir, Vec<(i8, i8)>>,
        min_steps: &AHashMap<Dir, u64>,
        moves: &AHashMap<(char, Dir), [Option<(Dir, u64)>; 3]>,
    ) -> ArrayVec<DirCombo, 6> {
        let mut solved = ArrayVec::new();

        for &pair in pairs {
            let [from, to] = pair.dirs();
            let from_entries = &entries[&from];
            if from_entries.is_empty() {
                continue;
            }

            let Some(&min_step) = min_steps.get(&to) else {
                continue;
            };
            if let Some(len) = self.astar(from, to, from_entries, min_step, moves) {
                new.insert((self.id, pair), len);
                solved.push(pair);
            }
        }

        solved
    }

    fn valid_entries(
        &self,
        moves: &AHashMap<(char, Dir), [Option<(Dir, u64)>; 3]>,
    ) -> AHashMap<Dir, Vec<(i8, i8)>> {
        let size = self.recursive.len() as i8;
        let mut entries: AHashMap<Dir, Vec<(i8, i8)>> =
            Dir::ALL.into_iter().map(|dir| (dir, Vec::new())).collect();

        for from in Dir::ALL {
            for i in 0..size {
                let (x, y) = match from {
                    Dir::N => (i, 0),
                    Dir::E => (size - 1, i),
                    Dir::S => (i, size - 1),
                    Dir::W => (0, i),
                };
                let tile = self.recursive[y as usize][x as usize];
                if moves.contains_key(&(tile, from)) {
                    entries.get_mut(&from).unwrap().push((x, y));
                }
            }
        }

        entries
    }

    fn astar(
        &self,
        from: Dir,
        to: Dir,
        entries: &[(i8, i8)],
        min_step: u64,
        moves: &AHashMap<(char, Dir), [Option<(Dir, u64)>; 3]>,
    ) -> Option<u64> {
        let size = self.recursive.len() as i8;
        let estimate = |x: i8, y: i8| {
            let distance = match to {
                Dir::N => y + 1,
                Dir::E => size - x,
                Dir::S => size - y,
                Dir::W => x + 1,
            };
            distance as u64 * min_step
        };
        let stride = self.recursive.len() + 2;
        let mut queue = BinaryHeap::with_capacity(64);
        let mut visited = vec![[u64::MAX; Dir::ALL.len()]; stride * stride];

        for &(x, y) in entries {
            visited[coord_to_index(x, y, stride)][from as usize] = 0;
            queue.push(Reverse((estimate(x, y), 0, (x, y), from)));
        }

        while let Some(Reverse((_, cost, (x, y), entry))) = queue.pop() {
            if x < 0 || x >= size || y < 0 || y >= size {
                return Some(cost - 1);
            }
            if cost > visited[coord_to_index(x, y, stride)][entry as usize] {
                continue;
            }

            let tile = self.recursive[y as usize][x as usize];
            let Some(exits) = moves.get(&(tile, entry)) else {
                continue;
            };
            for &(exit, step) in exits.iter().flatten() {
                let (dx, dy) = exit.delta();
                let (nx, ny) = (x + dx, y + dy);
                let outside = nx < 0 || nx >= size || ny < 0 || ny >= size;
                if outside && exit != to {
                    continue;
                }

                let new_cost = cost + step + 1;
                let next_entry = exit.opposite();
                let old_cost = &mut visited[coord_to_index(nx, ny, stride)][next_entry as usize];
                if new_cost < *old_cost {
                    *old_cost = new_cost;
                    let priority = new_cost + estimate(nx, ny);
                    queue.push(Reverse((priority, new_cost, (nx, ny), next_entry)));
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
    let mut recursion_cache: AHashMap<char, (ArrayVec<DirCombo, 6>, AHashMap<Dir, Vec<(i8, i8)>>)> =
        AHashMap::new();

    for i in 0..=expansion_count {
        let previous = &recursive_dists[i];
        let mut min_steps: AHashMap<Dir, u64> = AHashMap::new();
        let mut moves: AHashMap<(char, Dir), [Option<(Dir, u64)>; 3]> = AHashMap::new();
        for (&(tile, pair), &step) in previous {
            let [a, b] = pair.dirs();
            for dir in [a, b] {
                let min_step = min_steps.entry(dir).or_insert(u64::MAX);
                *min_step = (*min_step).min(step + 1);
            }
            for (from, to) in [(a, b), (b, a)] {
                let exits = moves.entry((tile, from)).or_insert([None, None, None]);
                *exits.iter_mut().find(|exit| exit.is_none()).unwrap() = Some((to, step));
            }
        }

        let mut new_recursion: AHashMap<(char, DirCombo), u64> = AHashMap::new();

        for room in parsed.values() {
            if let Some((pairs, entries)) = recursion_cache.get(&room.id) {
                room.solve_recursion(&mut new_recursion, pairs, entries, &min_steps, &moves);
            } else {
                let entries = room.valid_entries(&moves);
                let solved = room.solve_recursion(
                    &mut new_recursion,
                    &DirCombo::ALL,
                    &entries,
                    &min_steps,
                    &moves,
                );
                recursion_cache.insert(room.id, (solved, entries));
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

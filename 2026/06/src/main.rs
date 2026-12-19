/*
part 1:
we are installing a large square grid of lights, each light is connected to the orthagonally adjacent lights with wires
currently the lights are tangled up and we need to untangle them using instructions

7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3

which is light followed by what other lights it's connected to

the above example becomes

4--9--2
|  |  |
1--6--5
|  |  |
3--8--7

we need to identfy which light is in the middle of everything

part 2:

we need to set up teh grid in correct orientation by putting the lights with id's to correct positions
after we flip and rotate the grid, its in appropriate rotations, we need to find the coordinate of the light 2026





*/

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

use arrayvec::ArrayVec;

fn main() {
    let my_input = read_file("my_input.txt");

    part_1(&my_input);
    part_2(&my_input);
}

fn djiksta(from_num: i16, to_num: i16, num_map: &[ArrayVec<i16, 4>; 2500]) -> Vec<i16> {
    let mut distances: HashMap<i16, i16> = (0..num_map.len())
        .map(|k| (k as i16, i16::MAX / 2))
        .collect();
    distances.insert(from_num, 0);
    let mut previous: HashMap<i16, i16> = HashMap::new();

    let mut queue: BinaryHeap<Reverse<(i16, i16)>> = BinaryHeap::new();

    queue.push(Reverse((0, from_num)));

    while let Some(Reverse((curr_dist, curr_number))) = queue.pop() {
        for neighbour in num_map.get(curr_number as usize).unwrap() {
            let new_dist = curr_dist + 1;

            let prev_n_dist: &mut i16 = distances.get_mut(neighbour).unwrap();

            if new_dist < *prev_n_dist {
                queue.push(Reverse((curr_dist + 1, *neighbour)));
                *prev_n_dist = new_dist;
                previous.insert(*neighbour, curr_number);

                if *neighbour == to_num {
                    break;
                }
            }
        }
    }

    let mut path_nodes = vec![to_num];

    let mut next = previous[&to_num];

    while next != from_num {
        path_nodes.push(next);
        next = previous[&next];
    }

    path_nodes.push(from_num);

    path_nodes
}

fn bfs(start_num: i16, num_map: &[ArrayVec<i16, 4>; 2500]) -> [i16; 2500] {
    let mut steps_to_reach = [i16::MAX; 2500];

    let mut queue: Vec<i16> = Vec::new();
    let mut ext_queue: Vec<i16> = Vec::new();
    queue.push(start_num);

    let mut cost = 0;

    loop {
        while let Some(id) = queue.pop() {
            let id = id as usize;
            let prev_cost = steps_to_reach.get_mut(id).unwrap();
            if cost < *prev_cost {
                *prev_cost = cost;
                let new_ids = num_map.get(id).unwrap();
                ext_queue.extend(new_ids.iter());
            }
        }
        if ext_queue.is_empty() {
            break;
        }
        queue = ext_queue;
        ext_queue = Vec::new();
        cost += 1;
    }

    steps_to_reach
}

fn part_1(_my_input: &[String]) {
    let example_1 = read_file("example_1.txt");
    dbg!(&example_1);

    let example_1 = solution_1(&example_1);
    dbg!(&example_1);
    assert_eq!(example_1, 6);

    let start = Instant::now();
    let solution_1 = solution_1(_my_input);
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 1: {elapsed}µs");
    dbg!(solution_1);
}

fn part_2(_my_input: &[String]) {
    let example_2 = read_file("example_2.txt");
    dbg!(&example_2);

    let example_2 = solution_2(&example_2, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7);
    dbg!(&example_2);
    assert_eq!(example_2, (12, 22));

    let start = Instant::now();
    let solution_2 = solution_2(
        _my_input,
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    );
    let elapsed = start.elapsed().as_micros();
    println!("Time to solve problem 2: {elapsed}µs");
    dbg!(solution_2);
}

fn solution_1(input: &[String]) -> u64 {
    let point_map: [ArrayVec<i16, 4>; 2500] = parse_input(input);

    let corners: Vec<i16> = point_map
        .iter()
        .enumerate()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| k as i16)
        .collect();

    let mut dists: Vec<((i16, i16), Vec<i16>)> = vec![];

    for from_i in 0..(corners.len() - 1) {
        for to_i in (from_i + 1)..(corners.len()) {
            let from_node = corners[from_i];
            let to_node = corners[to_i];
            let path = djiksta(from_node, to_node, &point_map);

            dists.push(((from_node, to_node), path));
        }
    }

    let min_dist = dists.iter().map(|(_, d)| d.len()).min().unwrap();

    dists.retain(|(_, d)| d.len() == min_dist);

    let first_two = dists.remove(0);
    let second_two = dists
        .iter()
        .find(|(coords, _)| {
            let other = first_two.0;
            other.0 != coords.0 && other.0 != coords.1 && other.1 != coords.0 && other.1 != coords.1
        })
        .unwrap();

    assert!(first_two.1.len() % 2 == 1);
    assert!(second_two.1.len() % 2 == 1);

    let mid_point = (first_two.1.len() - 1) / 2;

    let first_middle = first_two.1[mid_point];
    let second_middle = second_two.1[mid_point];

    let middle_middle = djiksta(first_middle, second_middle, &point_map);

    let mid_point = (middle_middle.len() - 1) / 2;

    middle_middle[mid_point] as u64
}

fn solution_2(
    input: &[String],
    starting_coords: [(i16, (i16, i16)); 3],
    target_id: i16,
) -> (i16, i16) {
    let point_map: [ArrayVec<i16, 4>; 2500] = parse_input(input);

    // Ge corners by conenction count
    let corners: Vec<i16> = point_map
        .iter()
        .enumerate()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| k as i16)
        .collect();

    // dbg!(&corners);

    // get 2 corners that arent fully opposite of eachother
    // and 2 bfs to check where each coord is relative to 2 corners
    let reach_time_1 = bfs(corners[0], &point_map);
    let mut corner_reach_times: Vec<(i16, i16)> = corners
        .into_iter()
        .map(|c| (c, reach_time_1[c as usize]))
        .collect();

    corner_reach_times.sort_by_key(|(_, k)| *k);
    let other_corner = corner_reach_times[1].0;
    let grid_size = corner_reach_times[1].1;
    let reach_time_2 = bfs(other_corner, &point_map);

    // calculate X and Y based on reach times from 2 bfs
    let mut y_array = [0; 2500];
    for i in 0..y_array.len() {
        let y_coord = ((reach_time_1[i] + reach_time_2[i]) - grid_size) / 2;
        y_array[i] = y_coord;
    }
    let mut x_array = [0; 2500];

    for i in 0..x_array.len() {
        x_array[i] = reach_time_1[i] - y_array[i];
    }

    // set baseline diff to do rotations and flips on to determine what kinds of flips we have to do
    // to line up the coords
    let target_coords = (x_array[target_id as usize], y_array[target_id as usize]);
    let mut diff_between_target_and_coord_1 = (
        target_coords.0 as i16 - x_array[1] as i16,
        target_coords.1 as i16 - y_array[1] as i16,
    );

    let s_coord_1 = starting_coords[0].1;
    let s_coord_2 = starting_coords[1].1;

    let target_diff_1_2 = (
        s_coord_2.0 as i16 - s_coord_1.0 as i16,
        s_coord_2.1 as i16 - s_coord_1.1 as i16,
    );

    let mut current_diff_1_2 = (
        x_array[2] as i16 - x_array[1] as i16,
        y_array[2] as i16 - y_array[1] as i16,
    );

    // rotate and flip functions for relative difference
    let rotate_fn = move |coords| rotate_diff(coords);
    let rotate_x_fn = move |coords| flip_x_diff(coords);
    let rotate_y_fn = move |coords| flip_y_diff(coords);

    let mut ops: Vec<&dyn Fn((i16, i16)) -> (i16, i16)> = vec![];

    fn x_equal(c_1: (i16, i16), c_2: (i16, i16)) -> bool {
        c_1.0 == c_2.0
    }

    fn y_equal(c_1: (i16, i16), c_2: (i16, i16)) -> bool {
        c_1.1 == c_2.1
    }

    // flip until we have found a sequance
    while current_diff_1_2 != target_diff_1_2 {
        //dbg!("start");
        //dbg!(target_diff_1_2, current_diff_1_2);

        if x_equal(target_diff_1_2, current_diff_1_2) && !y_equal(target_diff_1_2, current_diff_1_2)
        {
            current_diff_1_2 = rotate_y_fn(current_diff_1_2);
            ops.push(&rotate_y_fn);
            // println!("reverse y");
            // dbg!(target_diff_1_2, current_diff_1_2);
        } else if !x_equal(target_diff_1_2, current_diff_1_2)
            && y_equal(target_diff_1_2, current_diff_1_2)
        {
            current_diff_1_2 = rotate_x_fn(current_diff_1_2);
            ops.push(&rotate_x_fn);
            // println!("reverse x");
            // dbg!(target_diff_1_2, current_diff_1_2);
        } else {
            current_diff_1_2 = rotate_fn(current_diff_1_2);
            ops.push(&rotate_fn);
            // println!("rotate");
            // dbg!(target_diff_1_2, current_diff_1_2);
        }

        //println!("again");
    }

    // flip the known difference between known coord and wanted coord
    for func in &ops {
        diff_between_target_and_coord_1 = func(diff_between_target_and_coord_1);
    }

    // apply the diff to get teh unknown coord
    (
        s_coord_1.0 + diff_between_target_and_coord_1.0,
        s_coord_1.1 + diff_between_target_and_coord_1.1,
    )
}

fn rotate_diff(d: (i16, i16)) -> (i16, i16) {
    (-d.1, d.0)
}
fn flip_x_diff(d: (i16, i16)) -> (i16, i16) {
    (-d.0, d.1)
}
fn flip_y_diff(d: (i16, i16)) -> (i16, i16) {
    (d.0, -d.1)
}

fn parse_input(input: &[String]) -> [ArrayVec<i16, 4>; 2500] {
    let mut connected: [ArrayVec<i16, 4>; 2500] = std::array::from_fn(|_| ArrayVec::new());

    let mut connected_set: HashMap<i16, HashSet<i16>> = HashMap::new();

    for line in input {
        let (from, to_str) = line.split_once("-").unwrap();

        let to_list: Vec<i16> = to_str
            .split(",")
            .map(|n| n.parse::<i16>().unwrap())
            .collect();
        let from_num = from.parse::<i16>().unwrap();

        for to_num in &to_list {
            let other_way_connected: &mut HashSet<i16> = connected_set.entry(*to_num).or_default();
            other_way_connected.insert(from_num);
        }

        let from_num_connections: &mut HashSet<i16> = connected_set.entry(from_num).or_default();

        from_num_connections.extend(to_list);
    }

    for (k, v) in connected_set {
        let indexes: ArrayVec<i16, 4> = v.into_iter().collect();
        connected[k as usize] = indexes;
    }

    connected
}

fn read_file(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).expect("File not found");
    let reader = BufReader::new(file);

    reader.lines().map_while(Result::ok).collect()
}

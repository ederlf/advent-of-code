use std::collections::HashMap;

fn calculate_distance(start: char, end: char) -> (usize, usize) {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let start_idx = waypoints.iter().position(|&c| c == start).unwrap();
    let end_idx = waypoints.iter().position(|&c| c == end).unwrap();
    if end_idx > start_idx {
        (end_idx - start_idx, end_idx)
    } else {
        (waypoints.len() - (start_idx - end_idx), end_idx)
    }
}

fn calculate_total_distance(input: &str) -> usize {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_idx = 0;
    let mut total_distance = 0;

    for c in input.chars() {
        if c.is_whitespace() {
            continue;
        }
        let distance_current_idx = calculate_distance(waypoints[current_idx], c);
        current_idx = distance_current_idx.1;
        total_distance += distance_current_idx.0;
    }
    total_distance
}

fn part1(input: String) -> String {
    calculate_total_distance(&input).to_string()
}

fn find_largest_distance(current: char, count: &mut HashMap<char, i32>) -> (char, usize) {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut target = current;
    let mut distance = 6;
    let mut current_idx = waypoints.iter().position(|&c| c == current).unwrap();
    loop {
        println!(
            "Current: {}, Target: {}, Distance: {}, Count: {:?}",
            current, target, distance, count
        );
        if let Some(v) = count.get_mut(&target) {
            if *v > 0 {
                *v -= 1;
                return (target, distance);
            } else {
                count.remove(&target);
            }
        }
        distance -= 1;
        if distance == 0 {
            return (target, distance);
        }
        current_idx = (current_idx + waypoints.len() - 1) % waypoints.len();
        target = waypoints[current_idx];
    }
}

fn part2(input: String) -> String {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut total_distance = 0;
    let mut new_program: Vec<char> = Vec::new();
    let mut count: HashMap<char, i32> = HashMap::new();
    for c in waypoints.iter() {
        count.insert(*c, 0);
    }

    for c in input.chars() {
        if c.is_whitespace() {
            continue;
        }
        if let Some(v) = count.get_mut(&c) {
            *v += 1;
        }
    }
    let mut current = 'r';
    let mut distance;
    while !count.is_empty() {
        (current, distance) = find_largest_distance(current, &mut count);
        new_program.push(current);
        total_distance += distance;
    }
    total_distance.to_string()
}

pub fn solve(input: String) -> (String, String) {
    (part1(input.clone()), part2(input.clone()))
}

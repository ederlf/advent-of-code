use std::collections::HashMap;

fn count_vec(input: String) -> Vec<(String, i32)> {
    let mut count: HashMap<String, i32> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        *count.entry(line.to_string()).or_insert(0) += 1;
    }
    let mut count_vec: Vec<(String, i32)> = count.into_iter().collect::<Vec<_>>();
    count_vec.sort_by(|a, b| b.1.cmp(&a.1));
    count_vec
}

fn part1(input: String) -> String {
    let count = count_vec(input);
    // top three most common lines
    let top_three: Vec<i32> = count
        .iter()
        .take(3)
        .map(|x| x.0.parse::<i32>().unwrap())
        .collect();
    // return the multiplication of the top three most common lines
    top_three.iter().product::<i32>().to_string()
}

fn part2(input: String) -> String {
    let count = count_vec(input);
    // top three least common lines
    let least_three: Vec<i32> = count
        .iter()
        .rev()
        .take(3)
        .map(|x| x.0.parse::<i32>().unwrap())
        .collect();
    // return the multiplication of the top three least common lines
    least_three.iter().product::<i32>().to_string()
}

pub fn solve(input: String) -> (String, String) {
    (part1(input.clone()), part2(input.clone()))
}

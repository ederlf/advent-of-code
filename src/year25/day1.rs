struct State {
    dial: i32,
    zeroes: i32,
    crossings: i32,
}

fn dials_at_zero_count(input: String) -> State {
    let state = State {
        dial: 50,
        zeroes: 0,
        crossings: 0,
    };
    let result = input.lines().fold(state, |mut state, line| {
        if line.is_empty() {
            return state;
        }
        let direction = line.chars().next().unwrap();
        let value: i32 = line[1..].parse().unwrap();
        let prev: i32 = state.dial;
        match direction {
            'L' => state.dial -= value,
            'R' => state.dial += value,
            _ => panic!("Invalid direction"),
        }
        state.crossings += (state.dial / 100).abs();

        println!("{} {}", state.dial, state.crossings);
        state.dial = ((state.dial + 100) % 100).abs();
        println!("{}", state.dial);
        if state.dial == 0 {
            state.zeroes += 1;
        }
        state
    });

    result
}

fn part1(input: String) -> String {
    dials_at_zero_count(input).zeroes.to_string()
}

fn part2(input: String) -> String {
    println!("Part 2");
    let result: State = dials_at_zero_count(input);
    (result.zeroes + result.crossings).to_string()
}

pub fn solve(input: String) -> (String, String) {
    (part1(input.clone()), part2(input.clone()))
}

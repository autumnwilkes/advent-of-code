pub fn part1() {
    let buff = std::fs::read_to_string("./src/aoc2015/day1/input.txt").unwrap();
    let mut count: i32 = 0;
    for c in buff.trim().chars() {
        count += if c == '(' { 1 } else { -1 };
    }
    println!("Advent of Code 2015 day 1 part 1: {count}");
}

pub fn part2() {
    let buff = std::fs::read_to_string("./src/aoc2015/day1/input.txt").unwrap();
    let mut count: i32 = 0;
    let mut idx = 0;
    for c in buff.trim().chars() {
        idx += 1;
        count += if c == '(' { 1 } else { -1 };
        if count < 0 {
            println!("Advent of Code 2015 day 1 part 2: {idx}");
            return;
        }
    }
    println!("No index found for Advent of Code 2015 day 1 part 2");
}

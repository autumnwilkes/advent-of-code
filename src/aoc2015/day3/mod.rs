use std::collections::{HashMap, HashSet};

pub fn part1() {
    let buff = std::fs::read_to_string("./src/aoc2015/day3/input.txt").unwrap();
    let mut houses: HashSet<(i32, i32)> = HashSet::new();
    let mut pos = (0, 0);
    let mut count = 1;
    houses.insert((0, 0));
    for c in buff.trim().chars().map(|c| match c {
        '<' => (0, -1),
        '>' => (0, 1),
        '^' => (-1, 0),
        'v' => (1, 0),
        _ => panic!("invalid char"),
    }) {
        pos = (pos.0 + c.0, pos.1 + c.1);
        if houses.insert(pos) {
            count += 1;
        }
    }
    println!("Advent of Code 2015 day 3 part 1: {count}")
}

pub fn part2() {
    let buff = std::fs::read_to_string("./src/aoc2015/day3/input.txt").unwrap();
    let mut houses: HashSet<(i32, i32)> = HashSet::new();
    let mut santa = (0, 0);
    let mut robo = (0, 0);
    let mut turn = false;
    let mut count = 1;
    houses.insert((0, 0));
    for c in buff.trim().chars().map(|c| match c {
        '<' => (0, -1),
        '>' => (0, 1),
        '^' => (-1, 0),
        'v' => (1, 0),
        _ => panic!("invalid char"),
    }) {
        if turn {
            santa = (santa.0 + c.0, santa.1 + c.1);
            if houses.insert(santa) {
                count += 1;
            }
        } else {
            robo = (robo.0 + c.0, robo.1 + c.1);
            if houses.insert(robo) {
                count += 1;
            }
        }
        turn = !turn;
    }
    println!("Advent of Code 2015 day 3 part 2: {count}")
}

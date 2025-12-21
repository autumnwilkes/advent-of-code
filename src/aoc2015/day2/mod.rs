use std::u32;

pub fn part1() {
    let buff = std::fs::read_to_string("./src/aoc2015/day2/input.txt").unwrap();
    let boxes = buff.trim().lines().map(|gift| {
        let mut iter = gift.split("x");
        Gift {
            x: iter.next().unwrap().parse().unwrap(),
            y: iter.next().unwrap().parse().unwrap(),
            z: iter.next().unwrap().parse().unwrap(),
        }
    });
    println!(
        "Advent of Code 2015 day 2 part 1: {}",
        boxes.fold(0, |acc, next| {
            acc + next.x * next.y * 2
                + next.x * next.z * 2
                + next.y * next.z * 2
                + std::cmp::min(
                    std::cmp::min(next.x * next.y, next.x * next.z),
                    next.y * next.z,
                )
        })
    );
}
struct Gift {
    x: u32,
    y: u32,
    z: u32,
}

pub fn part2() {
    let buff = std::fs::read_to_string("./src/aoc2015/day2/input.txt").unwrap();
    let boxes = buff.trim().lines().fold(0, |acc: i32, gift: &str| {
        acc + gift
            .split("x")
            .map(|coord| coord.parse::<i32>().unwrap())
            .reduce(|acc, next| acc + next)
            .unwrap()
            * 2
            - gift
                .split("x")
                .map(|coord| coord.parse::<i32>().unwrap())
                .max()
                .unwrap()
                * 2
            + gift
                .split("x")
                .map(|coord| coord.parse::<i32>().unwrap())
                .reduce(|acc, next| acc * next)
                .unwrap()
    });
    println!("Advent of Code 2015 day 2 part 2: {}", boxes);
}

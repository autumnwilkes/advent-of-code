use std::ops::Deref;

pub fn part1() {
    let buff = std::fs::read_to_string("./src/aoc2015/day4/input.txt")
        .unwrap()
        .trim()
        .to_owned();
    let mut iter = 0..;
    println!(
        "Advent of Code 2015 day 4 part 1: {}",
        loop {
            let i = iter.next().unwrap();
            // println!("{}", i);
            let val = md5::compute(buff.clone() + &*i.to_string()).0;
            if val[0] | val[1] | val[2] >> 4 == 0 {
                break i;
            }
            let y = str::from_utf8(&val);
        }
    );
}

pub fn part2() {
    let buff = std::fs::read_to_string("./src/aoc2015/day4/input.txt")
        .unwrap()
        .trim()
        .to_owned();
    let mut iter = 0..;
    println!(
        "Advent of Code 2015 day 4 part 2: {}",
        loop {
            let i = iter.next().unwrap();
            // println!("{}", i);
            let val = md5::compute(buff.clone() + &*i.to_string()).0;
            if val[0] | val[1] | val[2] == 0 {
                break i;
            }
            let y = str::from_utf8(&val);
        }
    );
}

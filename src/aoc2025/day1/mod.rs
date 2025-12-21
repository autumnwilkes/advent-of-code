use std::fs;

pub fn main() {
    let buff: String = fs::read_to_string("./src/aoc2025/day1/test.txt").unwrap();
    let mut rotation: i32 = 50;
    let mut count: u32 = 0;
    for line in buff.trim().split("\n") {
        let at_zero = rotation == 0;
        println!("{}", rotation);
        let rot: i32;
        let mut c = line.chars();
        let unparsed: &str = &line[1..line.len()];
        if c.next().unwrap() == 'R' {
            rot = unparsed.parse().unwrap();
        } else {
            rot = -unparsed.parse::<i32>().unwrap();
        }
        rotation += rot;
        if rotation < 0 && at_zero {
            count -= 1;
        }
        while rotation > 100 {
            rotation -= 100;
            count += 1;
        }
        while rotation < 0 {
            rotation += 100;
            count += 1;
        }
        if (rotation == 100) {
            rotation = 0;
        }
        if rotation == 0 {
            count += 1;
        }

        println!("{}, with a count of {}", rot, count);
    }
    println!("{}", count);
}

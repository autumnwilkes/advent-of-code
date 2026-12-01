use std::{collections::HashMap, fs};

pub fn part1(buff: String) {
    let parsed = buff.trim().split("\n").map(|a| a.parse::<u32>().unwrap());
    let mut count: HashMap<u32, u32> = HashMap::new();
    for num in parsed {
        count.insert(num, count.get(&num).unwrap_or(&0) + 1);
    }
    let mut common = ((0, 0), (0, 0), (0, 0));
    for pair in count.into_iter() {
        if pair.1 > common.0.1 {
            if pair.1 < common.1.1 {
                common.0 = pair;
            } else if pair.1 < common.2.1 {
                common.0 = common.1;
                common.1 = pair;
            } else {
                common.0 = common.1;
                common.1 = common.2;
                common.2 = pair;
            }
        }
    }
    println!("{}", common.0.0 * common.1.0 * common.2.0);
}

pub fn part2(buff: String) {
    let parsed = buff.trim().split("\n").map(|a| a.parse::<u32>().unwrap());
    let mut count: HashMap<u32, u32> = HashMap::new();
    for num in parsed {
        count.insert(num, count.get(&num).unwrap_or(&0) + 1);
    }
    let mut common = ((0, u32::MAX), (0, u32::MAX), (0, u32::MAX));
    for pair in count.into_iter() {
        if pair.1 < common.0.1 {
            if pair.1 > common.1.1 {
                common.0 = pair;
            } else if pair.1 > common.2.1 {
                common.0 = common.1;
                common.1 = pair;
            } else {
                common.0 = common.1;
                common.1 = common.2;
                common.2 = pair;
            }
        }
    }
    println!("{}", common.0.0 * common.1.0 * common.2.0);
}

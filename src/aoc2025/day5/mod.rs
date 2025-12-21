pub fn part1() {
    let buff = std::fs::read_to_string("./src/aoc2025/day5/input.txt").unwrap();
    let mut fresh_segments: Vec<(u128, u128)> = Vec::new();
    // let mut fresh: std::collections::HashSet<u128> = std::collections::HashSet::new();
    let mut lines = buff.lines();

    loop {
        let line = lines.next().unwrap();
        if line == "" {
            break;
        }
        let (start, end) = line.split_once("-").unwrap();
        // for i in start.parse::<u128>().unwrap()..=end.parse::<u128>().unwrap() {
        // fresh.insert(i);
        // }
        fresh_segments.push((start.parse::<u128>().unwrap(), end.parse::<u128>().unwrap()));
    }
    let mut count = 0;
    for line in lines {
        // if fresh.contains(&line.parse::<u128>().unwrap()) {
        // count += 1;
        // }
        let i = line.parse::<u128>().unwrap();

        // println!("{}", i);
        for (s, e) in &fresh_segments {
            if i >= *s && i <= *e {
                count += 1;
                break;
            }
        }
    }
    // println!("{:?}", fresh_segments);
    println!("{}", count);
}

pub fn part2() {
    let buff = std::fs::read_to_string("./src/aoc2025/day5/input.txt").unwrap();
    let mut fresh_segments: Vec<(u128, u128)> = Vec::new();
    // let mut fresh: std::collections::HashSet<u128> = std::collections::HashSet::new();
    let mut lines = buff.lines();

    loop {
        let line = lines.next().unwrap();
        if line == "" {
            break;
        }
        let (start, end) = line.split_once("-").unwrap();
        // for i in start.parse::<u128>().unwrap()..=end.parse::<u128>().unwrap() {
        // fresh.insert(i);
        // }
        let (mut s, mut e) = (start.parse::<u128>().unwrap(), end.parse::<u128>().unwrap());
        let mut i = 0;
        while i < fresh_segments.len() {
            // (1, 5) U (3, 7) = (1, 7)
            if s <= fresh_segments[i].0 && e >= fresh_segments[i].0 {
                // (1, 7) U (3, 5) = (1, 7)
                e = std::cmp::max(fresh_segments[i].1, e);
                println!("{:?}", fresh_segments[i]);
                fresh_segments.remove(i);
                continue;
            } else if s >= fresh_segments[i].0 && s <= fresh_segments[i].1 {
                s = fresh_segments[i].0;
                e = std::cmp::max(fresh_segments[i].1, e);
                fresh_segments.remove(i);
                continue;
            }
            i += 1;
        }
        if (s == e) {
            continue;
        }
        fresh_segments.push((s, e));
    }
    let mut sum = 0;
    for fresh_segment in fresh_segments {
        println!("{:?}", fresh_segment.1 - fresh_segment.0);
        sum += fresh_segment.1 - fresh_segment.0;
    }
    println!("{}", sum);
}

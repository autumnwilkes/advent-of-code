use std::collections::HashMap;

use itertools::Itertools;

pub fn part1(buff: String, pair: usize) {
    let parsed: Vec<(usize, usize, usize)> = buff
        .lines()
        .map(|line| {
            line.split(",")
                .map(|x| x.parse::<usize>().unwrap())
                .collect_tuple()
                .unwrap()
        })
        .collect();
    let mut pairs: HashMap<(usize, usize), usize> = HashMap::new();
    for i in 0..parsed.len() {
        for j in i + 1..parsed.len() {
            pairs.insert((i, j), dist(parsed[i], parsed[j]));
        }
    }
    let mut network: HashMap<usize, &Vec<usize>> = HashMap::new();
    for i in 0..parsed.len() {
        let a = vec![i];
        // network.insert(i, &a);
    }
    let mut sorted = pairs.iter().sorted_by(|first, second| {
        //
        todo!()
    });
    for _ in 0..pair {
        let (next, _) = sorted.next().unwrap();
        let mut new: Vec<usize> = network.get(&next.0).unwrap().to_vec();
        // new.append(&mut network.get(&next.1).unwrap().clone());
    }

    // for each pair, find the square of the distance between them, sort by this, then do calcs
    // based on res? Could be too large of numbers ig? (1,000,000 is fine nvm)
    // parse a list of tuples into networks somehow? Ig have a HashMap of vecs in a network, and each tuple merges the networks
}

fn dist(first: (usize, usize, usize), second: (usize, usize, usize)) -> usize {
    (first.0 - second.0).pow(2) + (first.1 - second.1).pow(2) + (first.2 - second.2).pow(2)
}

pub fn part2(buff: String, pairs: usize) {}

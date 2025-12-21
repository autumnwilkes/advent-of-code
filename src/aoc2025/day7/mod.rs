use std::collections::{HashMap, HashSet};
pub fn part1(buff: String) {
    let mut iter = buff.lines();
    let mut coords: std::collections::HashSet<usize> = std::collections::HashSet::from([iter
        .next()
        .unwrap()
        .chars()
        .enumerate()
        .find(|(_i, c)| *c == 'S')
        .unwrap()
        .0]);
    let mut count = 0;
    iter.for_each(|line| {
        let mut removed = vec![];
        let mut added = HashSet::new();
        for x in coords.iter() {
            if &line[*x..*x + 1] == "^" {
                removed.push(*x);
                added.insert(*x - 1);
                added.insert(*x + 1);
                count += 1;
            }
        }
        for r in removed {
            if !coords.remove(&r) {
                println!("failed removal! {}", r);
            }
        }
        for a in added {
            if !coords.insert(a) {}
        }
        /*println!(
            "{}",
            coords.iter().fold("".to_owned(), |acc, next| format!(
                "{}, {}",
                acc,
                next.to_string()
            ))
        )*/
    });
    println!("final value: {count}");
}
pub fn part2(buff: String) {
    let mut iter = buff.lines();
    let mut coords: std::collections::HashMap<usize, usize> = std::collections::HashMap::from([(
        iter.next()
            .unwrap()
            .chars()
            .enumerate()
            .find(|(_i, c)| *c == 'S')
            .unwrap()
            .0,
        1,
    )]);
    iter.for_each(|line| {
        let mut removed = vec![];
        let mut added = HashMap::new();
        for x in coords.iter() {
            if &line[*x.0..*x.0 + 1] == "^" {
                removed.push(*x.0);
            }
        }
        for r in removed {
            if let Some(i) = coords.remove(&r) {
                if let Some(sub) = added.insert(r + 1, i) {
                    added.insert(r + 1, i + sub);
                }
                if let Some(sub) = added.insert(r - 1, i) {
                    added.insert(r - 1, i + sub);
                }
            } else {
                println!("failed removal! {}", r);
            }
        }
        for (k, v) in added.iter() {
            if let Some(i) = coords.insert(*k, *v) {
                coords.insert(*k, i + v);
            }
        }
        println!(
            "{}",
            coords.iter().fold("".to_owned(), |acc, next| format!(
                "{}, {}",
                acc,
                next.0.to_string()
            ))
        )
    });
    println!(
        "final value: {}",
        coords.iter().fold(0, |acc, next| acc + next.1)
    );
}

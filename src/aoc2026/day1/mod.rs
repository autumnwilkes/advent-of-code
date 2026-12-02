use std::collections::{BTreeMap, HashMap};

pub fn day1(buff: String) {
    let parsed = buff.trim().split("\n").map(|a| a.parse::<u32>().unwrap());
    let mut count: HashMap<u32, u32> = HashMap::new();

    for num in parsed {
        count.insert(num, count.get(&num).unwrap_or(&0) + 1);
    }
    let mut vec: Vec<(u32, u32)> = count.into_iter().collect();
    vec.sort_by(|a, b| a.1.cmp(&b.1));
    println!("{}", vec[0].0 * vec[1].0 * vec[2].0);
    println!(
        "{}",
        vec[vec.len() - 1].0 * vec[vec.len() - 2].0 * vec[vec.len() - 3].0
    )
}

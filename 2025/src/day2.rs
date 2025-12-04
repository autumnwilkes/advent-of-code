pub fn main() {
    let buff: String = std::fs::read_to_string("input/day2.txt").unwrap();
    let mut sum = 0;
    for (lower, upper) in buff
        .trim()
        .split(",")
        .map(|range| range.split_once("-").unwrap())
    {
        println!("{}, {}", lower, upper);
        for id in lower.parse::<u128>().unwrap()..=upper.parse::<u128>().unwrap() {
            let y = id.to_string();
            println!("{id}");
            'label: for subsize in 1..=y.len() / 2 {
                let mut y_copy = &*y.clone();
                let (first, _) = y.split_at(subsize);
                if y.len() / subsize * subsize == y.len() {
                    let mut finished = true;
                    for _ in 0..y.len() / subsize {
                        let nth;
                        // println!("{}", y_copy);
                        (nth, y_copy) = y_copy.split_at(subsize);
                        if nth != first {
                            finished = false;
                            break;
                        }
                    }
                    if finished {
                        sum += id;
                        println!("new sum: {}", sum);
                        break 'label;
                    }
                }
            }
        }
    }
    println!("{}", sum);
}

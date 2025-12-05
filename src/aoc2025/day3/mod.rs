pub fn main() {
    let buff: String = std::fs::read_to_string("input/day3.txt").unwrap();
    let mut sum = 0;
    for line in buff.trim().split("\n") {
        let mut vals: Vec<u32> = vec![0; 12];
        let mut total: usize = 0;
        for (idx, int) in line.chars().map(|c| c as u32 - 48).enumerate() {
            let limit = std::cmp::min(11, line.len() - idx - 1);
            println!("{int}");
            for cmp in (0..=limit).rev() {
                if vals[cmp] < int {
                    vals[cmp] = int;
                    for i in 0..cmp {
                        vals[i] = 0;
                    }
                    break;
                }
            }
        }
        for i in vals.iter().rev() {
            total *= 10;
            total += *i as usize;
        }
        println!("{total}");
        sum += total;
    }

    println!("{sum}");
}

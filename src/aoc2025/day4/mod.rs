pub fn main() {
    let buff = std::fs::read_to_string("input/day4.txt").unwrap();
    let mut map: Vec<Vec<bool>> = buff
        .trim()
        .split("\n")
        .map(|line| line.chars().map(|cell| cell == '@').collect::<Vec<bool>>())
        .collect();
    let mut sum = 0;
    let mut added = -1;
    while (added != 0) {
        added = 0;
        for (row, col, tp) in map
            .clone()
            .iter()
            .enumerate()
            .map(|(row, line)| line.iter().enumerate().map(move |(col, tp)| (row, col, tp)))
            .flatten()
        {
            if !tp {
                continue;
            }
            let mut count = 0;
            if (col != 0 && row != 0 && map[row - 1][col - 1]) {
                count += 1;
            }
            if (col != 0 && map[row][col - 1]) {
                count += 1;
            }
            if (col != 0 && row != map.len() - 1 && map[row + 1][col - 1]) {
                count += 1;
            }
            if (row != map.len() - 1 && map[row + 1][col]) {
                count += 1;
            }
            if (col != map[0].len() - 1 && row != map.len() - 1 && map[row + 1][col + 1]) {
                count += 1;
            }
            if (col != map[0].len() - 1 && map[row][col + 1]) {
                count += 1;
            }
            if (col != map[0].len() - 1 && row != 0 && map[row - 1][col + 1]) {
                count += 1;
            }
            if (row != 0 && map[row - 1][col]) {
                count += 1;
            }
            if count < 4 {
                map[row][col] = false;
                added += 1;
                sum += 1;
            }
        }
    }
    println!("{sum}");
}

pub fn part1() {
    let buff = std::fs::read_to_string("./src/aoc2015/day5/input.txt").unwrap();
    println!(
        "{}",
        buff.trim()
            .lines()
            .map(|line| {
                line.chars().fold((0, false, true, '\0'), |acc, next| {
                    (
                        acc.0 + vowel(next),
                        acc.1 | (next == acc.3),
                        acc.2 && valid_pair(acc.3, next),
                        next,
                    )
                })
            })
            .filter(|(vowels, repeat, pairs, _)| (*vowels > 2) & repeat & pairs)
            .count()
    );
}
fn vowel(c: char) -> u32 {
    match c {
        'a' | 'e' | 'i' | 'o' | 'u' => 1,
        _ => 0,
    }
}
fn valid_pair(first: char, second: char) -> bool {
    match (first, second) {
        ('a', 'b') | ('c', 'd') | ('p', 'q') | ('x', 'y') => false,
        _ => true,
    }
}
pub fn part2() {
    let buff = std::fs::read_to_string("./src/aoc2015/day5/input.txt").unwrap();
    println!(
        "{}",
        buff.trim()
            .lines()
            .filter(|line| {
                let mut sandwich = false;
                let mut repeating = false;
                let mut seen: std::collections::HashSet<(char, char)> =
                    std::collections::HashSet::new();
                let mut past: (char, char) = ('\0', '\0');
                for c in line.chars() {
                    if c == past.0 {
                        sandwich = true;
                    }
                    if seen.contains(&(past.1, c)) {
                        repeating = true;
                    }
                    seen.insert(past);
                    past.0 = past.1;
                    past.1 = c;
                }
                sandwich & repeating
            })
            .count()
    );
}

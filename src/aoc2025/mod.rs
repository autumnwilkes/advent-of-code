/*mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
pub fn main() {
    day6::main();
}*/

macro_rules! general {
    ($s:ident, $x:expr) => {
        mod $s;
        pub fn main() {
            let buff: String =
                std::fs::read_to_string(format!("./src/aoc2025/{}/{}", stringify!($s), $x))
                    .unwrap();
            $s::part1(buff.clone());
            $s::part2(buff);
        }
    };
}
macro_rules! test {
    ($s:ident) => {
        general!($s, "test.txt");
    };
}

macro_rules! run {
    ($s:ident) => {
        general!($s, "input.txt");
    };
}
macro_rules! both {
    ($s:ident) => {
        mod $s;
        pub fn main() {
            let b1: String =
                std::fs::read_to_string(format!("./src/aoc2025/{}/{}", stringify!($s), "test.txt"))
                    .unwrap();
            let b2: String = std::fs::read_to_string(format!(
                "./src/aoc2025/{}/{}",
                stringify!($s),
                "input.txt"
            ))
            .unwrap();
            $s::part1(b1.clone(), 10);
            $s::part1(b2.clone(), 1000);
            $s::part2(b1.clone(), 10);
            $s::part2(b2.clone(), 1000);
        }
    };
}
both!(day8);

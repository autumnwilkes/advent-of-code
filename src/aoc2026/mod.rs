macro_rules! general {
    ($s:ident, $x:expr) => {
        mod $s;
        pub fn main() {
            let buff: String =
                std::fs::read_to_string(format!("./src/aoc2026/{}/{}", stringify!($s), $x))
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
                std::fs::read_to_string(format!("./src/aoc2026/{}/{}", stringify!($s), "test.txt"))
                    .unwrap();
            let b2: String = std::fs::read_to_string(format!(
                "./src/aoc2026/{}/{}",
                stringify!($s),
                "input.txt"
            ))
            .unwrap();
            $s::day1(b1);
            $s::day1(b2);
        }
    };
}
both!(day1);

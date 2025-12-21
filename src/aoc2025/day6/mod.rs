pub fn part1(buff: String) {
    let length = buff
        .split_once("\n")
        .unwrap()
        .0
        .split(" ")
        .filter(|n| n != &"")
        .collect::<Vec<&str>>()
        .len();
    let mut calcs: Vec<Vec<u128>> = vec![vec![]; length];
    let mut ops = "".split("").collect::<Vec<&str>>();
    for line in buff.trim().lines() {
        if let Some(c) = line.chars().next()
            && (c == '*' || c == '+')
        {
            ops = line.split(" ").filter(|n| n != &"").collect();
            break;
        }
        println!("{}", line);
        let parsed = line
            .split(" ")
            .filter(|n| !n.is_empty())
            .map(|num| num.parse::<u128>().unwrap())
            .collect::<Vec<_>>();
        for i in 0..parsed.len() {
            calcs[i].push(parsed[i]);
        }
    }
    let mut sum = 0;
    println!("{:?}", calcs);
    for i in 0..calcs.len() {
        sum += match ops[i] {
            "+" => calcs[i]
                .clone()
                .into_iter()
                .reduce(|acc, next| (acc + next)),
            "*" => calcs[i]
                .clone()
                .into_iter()
                .reduce(|acc, next| (acc * next)),
            _ => panic!(),
        }
        .unwrap();
    }
    println!("{sum}");
}

pub fn part2(buff: String) {
    let length = buff
        .split_once("\n")
        .unwrap()
        .0
        .split(" ")
        .filter(|n| n != &"")
        .collect::<Vec<&str>>()
        .len();
    let mut calcs: Vec<Vec<Option<u32>>> =
        vec![vec![]; buff.split_once("\n").unwrap().0.chars().count()];
    let mut ops = "".split("").collect::<Vec<&str>>();
    for line in buff.trim().lines() {
        if let Some(c) = line.chars().next()
            && (c == '*' || c == '+')
        {
            ops = line.split(" ").filter(|n| n != &"").collect();
            break;
        }
        println!("{}", line);
        let parsed = line.chars().map(|c| c.to_digit(10)).collect::<Vec<_>>();
        for i in 0..parsed.len() {
            calcs[i].push(parsed[i]);
        }
    }
    let mut sum = 0;
    // println!("{:?}", calcs);
    let parsed = calcs
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            line.into_iter().fold(0, |acc, n| {
                if n == None {
                    acc
                } else {
                    acc * 10 + n.unwrap()
                }
            }) as u64
        })
        .collect::<Vec<u64>>();
    let mut i = 0;
    let mut tmp = if ops[0] == "+" { 0 } else { 1 };
    println!("{:?}", ops);
    for l in parsed {
        if (l == 0) {
            i += 1;
            println!("line calc: {} with op: {}", tmp, ops[i - 1]);

            sum += tmp;
            if i == ops.len() {
                break;
            }
            tmp = if ops[i] == "+" { 0 } else { 1 };
            continue;
        };
        println!("col: {}", l);
        match ops[i] {
            "+" => tmp += l,
            "*" => tmp *= l,
            _ => panic!(),
        }
    }
    sum += tmp;

    println!("line calc: {} with op: {}", tmp, ops[i - 1]);
    // println!("{:?}", parsed);
    println!("{sum}");
}

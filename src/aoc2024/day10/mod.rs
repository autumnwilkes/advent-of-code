use std::collections::HashSet;
use std::fs;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Node {
    pub next_nodes: Vec<Node>,
    pub val: u32,
    pub pos: (usize, usize),
}

impl Node {}

pub fn main() {
    let buff = fs::read_to_string("./test/day10.txt").unwrap();
    let mut id = 0;
    let mut arr: Vec<Vec<u32>> = buff
        .lines()
        .map(|line| {
            id += 1;
            line.chars()
                .map(|char| char.to_digit(10).unwrap())
                .collect()
        })
        .collect();

    let mut nodes: Vec<Node> = arr
        .iter()
        .enumerate()
        .map(|(x, line)| {
            line.iter()
                .enumerate()
                .filter(|(y, height)| **height == 0)
                .map(move |(y, height)| Node {
                    next_nodes: Vec::new(),
                    val: *height,
                    pos: (x, y),
                })
                .collect::<Vec<Node>>()
        })
        .flatten()
        .collect();

    /*    for x in 0..node_arr.len() {
        for y in 0..node_arr.get(0).unwrap().len() {
            node_arr
                .get_mut(x)
                .unwrap()
                .get_mut(y)
                .unwrap()
                .try_add_all(&node_arr, x, y);
        }
    }*/
    nodes.iter_mut().for_each(|node| add_adjacent(&arr, node));
}

const ADJACENTS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn search(node: &Node) -> HashSet<(usize, usize)> {
    let mut ends = HashSet::new();
    node.next_nodes.iter().for_each(|n_node| {
        if n_node.val == 9 {
            ends.insert(n_node.pos);
        } else {
            ends.extend(search(&n_node));
        }
    });
    ends
}

fn add_adjacent(map: &Vec<Vec<u32>>, node: &mut Node) {
    ADJACENTS.iter().for_each(|(x, y)| {
        let conv: (isize, isize) = (
            node.pos.0.try_into().unwrap(),
            node.pos.1.try_into().unwrap(),
        );
        let moved = (conv.0 + x, conv.1 + y);
        if moved.0 || moved.1.try_into::<usize>().is_err() {
            return;
        }
        let pos: (usize, usize) = (
            (conv.0 + x).try_into().unwrap(),
            (conv.1 + y).try_into().unwrap(),
        );
        if *map.get(pos.0).unwrap().get(pos.1).unwrap() == node.val + 1 {
            let mut next_node = Node {
                next_nodes: Vec::new(),
                val: node.val + 1,
                pos,
            };

            add_adjacent(map, &mut next_node);
            node.next_nodes.push(next_node);
        }
    })
}

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

type CoordDimension = usize;
type Coord = (CoordDimension, CoordDimension);
struct Node {
    risk: u8,
    coords: Coord
}
struct Cave {
    width: CoordDimension,
    height: CoordDimension,
    nodes: Vec<Vec<Node>>
}

fn main() {
    let input = include_str!("../input.txt");
    //let input = include_str!("../input-sample.txt");

    let cave = parse_cave(input);
    let part1 = find_min_risk(&cave);
    println!("Part 1: {part1}");

    let cave = grow_cave(&cave);
    //for line in cave.nodes {
    //    for n in line {
    //        print!("{}", n.risk);
    //    }
    //    println!("");
    //}
    let part2 = find_min_risk(&cave);
    println!("Part 2: {part2}");
}

fn find_min_risk(cave: &Cave) -> i32 {
    let mut visited: HashSet<Coord> = HashSet::new();
    let mut queue: BinaryHeap<Reverse<(i32, Coord)>> = BinaryHeap::new();
    visited.insert((0, 0));
    queue.push(Reverse((0, (0, 0))));
    while let Some(Reverse((risk, coords))) = queue.pop() {
        for (nx, ny) in neighbors(&coords, &cave) {
            if visited.contains(&(nx, ny)) { continue; }
            visited.insert((nx, ny));

            let n = &cave.nodes[ny][nx];
            let new_risk = risk + (n.risk as i32);
            queue.push(Reverse((new_risk, (nx, ny))));

            if nx == cave.width - 1 && ny == cave.height - 1 {
                return new_risk;
            }
        }
    }
    -1
}

fn neighbors(coord: &Coord, cave: &Cave) -> Vec<Coord> {
    vec![(-1i32, 0i32), (0, -1), (0, 1), (1, 0)]
        .iter()
        .map(|(dx, dy)| ((coord.0 as i32 + dx) as CoordDimension, (coord.1 as i32 + dy) as CoordDimension))
        .filter(|(x, y)| *x >= 0 && *x < cave.width && *y >= 0 && *y < cave.height)
        .collect()
}

fn grow_cave(input: &Cave) -> Cave {
    Cave {
        width: input.width * 5,
        height: input.height * 5,
        nodes: (0..(input.height * 5)).map(|y|
            (0..(input.width * 5)).map(|x|
                Node {
                    coords: (x, y),
                    risk: (input.nodes[y%input.height][x%input.width].risk - 1 + ((y / input.height) + (x / input.width)) as u8) % 9 + 1
                }
            ).collect()
        ).collect()
    }
}

fn parse_cave(input: &str) -> Cave {
    let nodes: Vec<Vec<Node>> = input.lines().enumerate()
        .map(|(y, line)|
            line.chars().enumerate()
                .map(move |(x, ch)|
                    Node {
                        risk: ch as u8 - '0' as u8,
                        coords: (x as CoordDimension, y as CoordDimension)
                    }
                )
                .collect()
        )
        .collect();
    Cave {
        width: nodes[0].len() as CoordDimension,
        height: nodes.len() as CoordDimension,
        nodes
    }
}

pub mod equations;

use std::collections::{HashMap, HashSet, VecDeque};
use std::collections::hash_map::Entry;
use num_rational::Rational64;

type Vector = (i32, i32);

#[derive(Debug)]
enum Operation<'a> {
    IsAt(Vector),
    IsFrom(Vector, &'a str),
    IsBetween(&'a str, &'a str)
}

#[derive(Debug)]
struct Statement<'a> {
    name: &'a str,
    op: Operation<'a>
}


#[derive(Debug, Copy, Clone)]
enum Value<'a> {
    Name(&'a str),
    Vector(Vector)
}

#[derive(Debug)]
enum Statement2<'a> {
    //IsAt(Value<'a>, Vector),
    IsFrom(Value<'a>, Vector, Value<'a>),
    IsBetween(Value<'a>, Value<'a>, Value<'a>)
}

fn main() {
    let input = parse(include_str!("../input.txt"));
    let evaluated = evaluate_all(&input);

    let Some(p1) = evaluated.get("SHOVEL") else { panic!("Could not solve part 1"); };
    println!("Part 1: {},{}", p1.0, p1.1);

    // println!("{:?}", evaluated.get("X"));
    // for s in input.iter() {
    //     if !is_completely_known(&s, &evaluated) {
    //         println!("Unknown  {:?}", s);
    //     }
    // }
    //
    // for s in input.iter() {
    //     if is_completely_known(&s, &evaluated) {
    //         println!("Known  {:?}", s);
    //     }
    // }
    //
    // fn is_completely_known(s: &Statement, solved: &HashMap<&str, Vector>) -> bool {
    //     match s.op {
    //         Operation::IsAt(_) => solved.contains_key(s.name),
    //         Operation::IsFrom(_, o) => solved.contains_key(s.name) && solved.contains_key(o),
    //         Operation::IsBetween(a, b) => solved.contains_key(s.name) && solved.contains_key(a) && solved.contains_key(b)
    //     }
    //}
}

fn part2<'a>(input: &[Statement<'a>]) {
    let mut name_to_idx: HashMap<&'a str, usize> = HashMap::new();
    let mut idx_to_name: HashMap<usize, &'a str> = HashMap::new();

    let mut next_idx = 0usize;
    for n in input.iter().flat_map(get_names) {
        if name_to_idx.contains_key(n) { continue };
        name_to_idx.insert(n, next_idx.clone());
        idx_to_name.insert(next_idx.clone(), n);
        next_idx += 1;
    }

    let mut equations: Vec<equations::Equation> = Vec::new();
    for s in input {
        match s.op {
            Operation::IsAt((x, y)) => {
                equations.push((vec![(name_to_idx[s.name], Rational64::from_integer(1))], (Rational64::from_integer(x as i64), Rational64::from_integer(y as i64))));
            },
            Operation::IsFrom((x, y), other) => {
                // name_to_idx[s.name]
                // name_to_idx[other]
                // s.name is x,y from other
                // B is +17,-161 from A (which is at 10606,13707). So, B must be at 10623,13546
                // A + (x,y) = B
                // A + -1*B = -1*(x,y)

                equations.push(
                    (
                        vec![
                            (name_to_idx[s.name], Rational64::from_integer(1)), // 1 * s.name
                            (name_to_idx[other], Rational64::from_integer(-1)) // -1 * other
                        ],
                        (Rational64::from_integer(-x as i64), Rational64::from_integer(-y as i64)) // -1 * (x, y)
                    )
                );
            },
            Operation::IsBetween(a, b) => {
                // 2*s.name = a + b
                // 2*s.name -a -b = 0,0

                equations.push(
                    (
                        vec![
                            (name_to_idx[s.name], Rational64::from_integer(2)), // 2 * s.name
                            (name_to_idx[a], Rational64::from_integer(-1)), // -1 * a
                            (name_to_idx[b], Rational64::from_integer(-1)) // -1 * b
                        ],
                        (Rational64::ZERO, Rational64::ZERO) // 0,0
                    )
                );
            }
        }
    }

    let solved = equations::solve(&equations);
    

    fn get_names<'a>(s: &Statement<'a>) -> Vec<&'a str> {
        match s.op {
            Operation::IsAt(_) => { vec![s.name] }
            Operation::IsFrom(_, a) => { vec![s.name, a] }
            Operation::IsBetween(a, b) => { vec![s.name, a, b] }
        }
    }
}

fn parse(input: &str) -> Vec<Statement<'_>> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> Statement<'_> {
    let (name, op) = line.split_once(" is ").unwrap();
    if op.starts_with("at ") {
        let coords = op.trim_matches([' ', 'a', 't']).split_once(',').unwrap();
        let (x, y) = (coords.0.parse().unwrap(), coords.1.parse().unwrap());
        Statement {
            name,
            op: Operation::IsAt((x, y))
        }
    } else if op.starts_with("between") {
        let (x, y) = &op[8..].split_once(" and ").unwrap();
        Statement {
            name,
            op: Operation::IsBetween(*x, *y)
        }
    } else {
        let (diff, base) = op.split_once(" from ").unwrap();
        let coords = diff.split_once(',').unwrap();
        let (x, y) = (coords.0.parse().unwrap(), coords.1.parse().unwrap());
        Statement {
            name,
            op: Operation::IsFrom((x, y), base)
        }
    }
}

fn evaluate_all<'a>(statements: &[Statement<'a>]) -> HashMap<&'a str, Vector> {
    let mut res = HashMap::new();

    let mut solved_at_least_one = true;
    while solved_at_least_one {
        solved_at_least_one = false;
        for s in statements {
            if !res.contains_key(s.name) {
                match s.op {
                    Operation::IsAt(vector) => {
                        res.insert(s.name, vector);
                        solved_at_least_one = true;
                    },
                    Operation::IsFrom((dx, dy), base) => {
                        if let Some((base_x, base_y)) = res.get(base) {
                            res.insert(s.name, (base_x + dx, base_y + dy));
                            solved_at_least_one = true;
                        }
                    },
                    Operation::IsBetween(a, b) => {
                        if let Some((ax, ay)) = res.get(a) &&
                            let Some((bx, by)) = res.get(b) {
                            res.insert(s.name, ((ax + bx) / 2, (ay + by) / 2));
                            solved_at_least_one = true;
                        }
                    }
                }
            } else {
                let (cx, cy) = res.get(s.name).unwrap();
                match s.op {
                    Operation::IsBetween(a, b) => {
                        if res.contains_key(a) && !res.contains_key(b) {
                            let (ax, ay) = res.get(a).unwrap();
                            let (bx, by) = (*ax + 2 * (*cx - *ax), *ay + 2 * (*cx - *ay));
                            res.insert(b, (bx, by));
                            solved_at_least_one = true;
                        } else if !res.contains_key(a) && res.contains_key(b) {
                            let (bx, by) = res.get(b).unwrap();
                            let (ax, ay) = (*bx + 2 * (*cx - *bx), *by + 2 * (*cx - *by));
                            res.insert(a, (ax, ay));
                            solved_at_least_one = true;
                        }
                    },
                    Operation::IsFrom((dx, dy), other) => {
                        if !res.contains_key(other) {
                            let (ox, oy) = (cx - dx, cy - dy);
                            res.insert(other, (ox, oy));
                            solved_at_least_one = true;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    res
}

fn is_completely_known(s: &Statement, solved: &HashMap<&str, Vector>) -> bool {
    match s.op {
        Operation::IsAt(_) => solved.contains_key(s.name),
        Operation::IsFrom(_, o) => solved.contains_key(s.name) && solved.contains_key(o),
        Operation::IsBetween(a, b) => solved.contains_key(s.name) && solved.contains_key(a) && solved.contains_key(b)
    }
}

fn part2_old(input: &Vec<Statement<'_>>) {
    let evaluated1 = evaluate_all(input);

    let mut statements: Vec<Statement2> = input.iter()
        .filter(|s| !is_completely_known(s, &evaluated1))
        .map(to_statement2).collect();
    update_statements(&mut statements, &evaluated1);

    let mut edges: Vec<(&str, &str, Vector)> = Vec::new();
    for s in statements.iter().filter(|s| if let Statement2::IsFrom(_, _, _) = s { true } else { false }) {
        if let Statement2::IsFrom(a, v, b) = s {
            if let Value::Name(na) = *a && let Value::Name(nb) = *b {
                edges.push((na, nb, v.clone()));
            }
        }
    }
    let islands = find_islands(edges);


    // for st in statements {
    //     println!("{:?}", st);
    // }

    fn to_statement2<'a>(st1: &Statement<'a>) -> Statement2<'a> {
        match st1.op {
            Operation::IsAt(_) => panic!("Should be solved"), //Statement2::IsAt(Value::Name(st1.name), v),
            Operation::IsFrom(v, other) => Statement2::IsFrom(Value::Name(st1.name), v, Value::Name(other)),
            Operation::IsBetween(a, b) => Statement2::IsBetween(Value::Name(st1.name), Value::Name(a), Value::Name(b))
        }
    }
}

fn find_islands(edges: Vec<(&str, &str, Vector)>) {
    let nodes: HashSet<&str> = edges.iter().flat_map(|(a, b, _)| vec![*a, *b]).collect();
    let mut islands: Vec<HashSet<&str>> = Vec::new();
    //let mut island_by_node: HashMap<&str, &HashSet<&str>> = HashMap::new();

    for n in nodes {
        let island = bfs(n, &edges);
        islands.push(island);
    }

    for i in islands {
        println!("Island:");
        for n in i {
            print!(" {}", n);
        }

        println!()
    }
}

fn bfs<'a>(n: &'a str, edges: &[(&'a str, &'a str, Vector)]) -> HashSet<&'a str> {
    let mut queue: VecDeque<&str> = VecDeque::new();
    let mut visited: HashSet<&str> = HashSet::new();

    queue.push_back(n);
    while let Some(n) = queue.pop_front() {
        if visited.contains(n) { continue };
        visited.insert(n);

        for (a, b, _) in edges.iter().filter(|(a, b, _)| *a == n || *b == n) {
            if !visited.contains(*a) { queue.push_back(*a); }
            if !visited.contains(*b) { queue.push_back(*b); }
        }
    }

    visited
}


fn update_statements(statements: &mut Vec<Statement2<'_>>, evaluated1: &HashMap<&str, Vector>) {
    for st in &mut *statements {
        match st {
            //Statement2::IsAt(_, _) => panic!("shouldn't be here"),
            Statement2::IsFrom(a, _v, b) => {
                if let Value::Name(na) = a && let Some(va) = evaluated1.get(na) {
                    *a = Value::Vector(*va);
                }
                if let Value::Name(nb) = b && let Some(vb) = evaluated1.get(nb) {
                    *b = Value::Vector(*vb);
                }
            },
            Statement2::IsBetween(a, b, c) => {
                if let Value::Name(na) = a && let Some(va) = evaluated1.get(na) {
                    *a = Value::Vector(*va);
                }
                if let Value::Name(nb) = b && let Some(vb) = evaluated1.get(nb) {
                    *b = Value::Vector(*vb);
                }
                if let Value::Name(nc) = c && let Some(vc) = evaluated1.get(nc) {
                    *c = Value::Vector(*vc);
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{evaluate_all, parse, part2};

    #[test]
    fn test2() {
        part2(&parse(include_str!("../input.txt")));
    }

    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test1() {
        let statements = parse(INPUT);
        let evaluated = evaluate_all(&statements);
        println!("{:?}", evaluated);
        assert_eq!(Some(&(10185,13797)), evaluated.get("SHOVEL"));
    }
}
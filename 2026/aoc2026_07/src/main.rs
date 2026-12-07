use std::collections::HashMap;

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

fn main() {
    let input = parse(include_str!("../input.txt"));
    let evaluated = evaluate_all(&input);

    let Some(p1) = evaluated.get("SHOVEL") else { panic!("Could not solve part 1"); };
    println!("Part 1: {},{}", p1.0, p1.1);

    println!("{:?}", evaluated.get("X"));

    for s in input.iter() {
        if !is_completely_known(&s, &evaluated) {
            println!("Unknown  {:?}", s);
        }
    }

    for s in input.iter() {
        if is_completely_known(&s, &evaluated) {
            println!("Known  {:?}", s);
        }
    }


    fn is_completely_known(s: &Statement, solved: &HashMap<&str, Vector>) -> bool {
        match s.op {
            Operation::IsAt(_) => solved.contains_key(s.name),
            Operation::IsFrom(_, o) => solved.contains_key(s.name) && solved.contains_key(o),
            Operation::IsBetween(a, b) => solved.contains_key(s.name) && solved.contains_key(a) && solved.contains_key(b)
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

#[cfg(test)]
mod test {
    use crate::{evaluate_all, parse};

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
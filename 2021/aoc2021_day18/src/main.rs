use crate::SnailfishNumber::Number;
use std::fmt;
use std::fmt::write;

#[derive(PartialEq, Clone)]
enum SnailfishNumber {
    Number(usize),
    Pair(Box<SnailfishNumber>, Box<SnailfishNumber>)
}

impl fmt::Debug for SnailfishNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnailfishNumber::Number(v) => write!(f, "{v}"),
            SnailfishNumber::Pair(a, b) => write!(f, "[{:?},{:?}]", a, b)
        }
    }
}

fn main() {
    let input = include_str!("../input.txt");

    let p1 = total_part1(input);
    println!("Part 1: {p1}");

    let p2 = total_part2(input);
    println!("Part 2: {p2}");
}

fn total_part1(input: &str) -> usize {
    let input: Vec<SnailfishNumber> = input.lines().map(|l| parse_snailfish_number(l)).collect();

    let result = input.into_iter().reduce(|n0, n1| {
        let mut res = SnailfishNumber::Pair(Box::new(n0), Box::new(n1));
        reduce(&mut res);
        res
    }).unwrap();
    let result_magnitude = magnitude(&result);

    result_magnitude
}

fn total_part2(input: &str) -> usize {
    let input: Vec<SnailfishNumber> = input.lines().map(|l| parse_snailfish_number(l)).collect();

    let mut max: usize = 0;
    for i in 0..input.len() {
        for j in 0..input.len() {
            if i == j { continue; }

            let n0 = input[i].clone();
            let n1 = input[j].clone();

            let mut sum = SnailfishNumber::Pair(Box::new(n0), Box::new(n1));
            reduce(&mut sum);
            let sum_magnitude = magnitude(&sum);
            if sum_magnitude > max {
                max = sum_magnitude;
            }
        }
    }
    max
}

fn magnitude(sn: &SnailfishNumber) -> usize {
    match sn {
        Number(value) => *value,
        SnailfishNumber::Pair(l, r) => 3 * magnitude(l) + 2 * magnitude(r)
    }
}

fn find_to_explode(sn: &SnailfishNumber, depth: usize) -> Option<Vec<usize>> {
    match sn {
        SnailfishNumber::Number(_) => None,
        SnailfishNumber::Pair(_, _) if depth >= 4 => Some(vec![]),
        SnailfishNumber::Pair(sn1, sn2) => {
            if let Some(x) = find_to_explode(sn1, depth + 1) {
                let mut res = x.clone();
                res.insert(0, 0);
                return Some(res);
            }
            if let Some(x) = find_to_explode(sn2, depth + 1) {
                let mut res = x.clone();
                res.insert(0, 1);
                return Some(res);
            }
            return None;
        }
    }
}

fn explode(sn: &mut SnailfishNumber, depth: usize) -> Option<(Option<usize>, Option<usize>)> {
    match sn {
        SnailfishNumber::Number(_) => None,
        SnailfishNumber::Pair(sn0, sn1) if depth >= 4 => {
            match (&**sn0, &**sn1) {
                (Number(n0), Number(n1)) => {
                    let (l, r) = (*n0, *n1);
                    *sn = SnailfishNumber::Number(0);
                    Some((Some(l), Some(r)))
                },
                _ => panic!()
            }
        },
        SnailfishNumber::Pair(sn0, sn1) => {
            if let Some((l, r)) = explode(sn0, depth + 1) {
                if let Some(r) = r {
                    add_to(sn1, 0, r);
                }
                Some((l, None))
            } else if let Some((l, r)) = explode(sn1, depth + 1) {
                if let Some(l) = l {
                    add_to(sn0, 1, l);
                }
                Some((None, r))
            } else {
                None
            }
        }
    }
}

fn split(sn: &mut SnailfishNumber) -> bool {
    match sn {
        SnailfishNumber::Number(v) if *v >= 10 => {
            *sn = SnailfishNumber::Pair(Box::new(SnailfishNumber::Number(*v / 2)), Box::new(SnailfishNumber::Number((*v + 1) / 2)));
            true
        },
        SnailfishNumber::Number(_) => false,
        SnailfishNumber::Pair(sn0, sn1) => {
            if split(sn0) {
                true
            } else if split(sn1) {
                true
            } else {
                false
            }
        }
    }
}

fn reduce(sn: &mut SnailfishNumber) {
    while explode(sn, 0).is_some() || split(sn) { }
}

fn add_to(sn: &mut SnailfishNumber, idx: u8, value: usize) {
    match sn {
        SnailfishNumber::Number(v0) => { *v0 += value; },
        SnailfishNumber::Pair(l, r) => {
            if idx == 0 {
                add_to(l, idx, value);
            } else {
                add_to(r, idx, value);
            }
        }
    }
}

fn parse_snailfish_number(line: &str) -> SnailfishNumber {
    let mut stack: Vec<SnailfishNumber> = Vec::new();

    for ch in line.trim().chars() {
        match ch {
            '[' => {}
            ']' => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(SnailfishNumber::Pair(Box::new(a), Box::new(b)));
            }
            ',' => {}
            ch if '0' <= ch && ch <= '9' => {
                let v = (ch as u8 - '0' as u8) as usize;
                let sn = SnailfishNumber::Number(v);
                stack.push(sn);
            }
            _ => panic!()
        }
    }

    stack.pop().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::SnailfishNumber::{Number, Pair};

    #[test]
    fn test_explode1() {
        let mut n1 = parse_snailfish_number("[[[[[4,3],4],4],[7,[[8,4],9]]],[1,1]]");
        explode(&mut n1, 0);
        let expected = parse_snailfish_number("[[[[0,7],4],[7,[[8,4],9]]],[1,1]]");

        println!("1a: {:?}", n1);
        println!("1e: {:?}", expected);

        assert_eq!(n1, expected);
        explode(&mut n1, 0);

        let expected = Pair(Box::new(Pair(Box::new(Pair(Box::new(Pair(Box::new(Number(0)), Box::new(Number(7)))), Box::new(Number(4)))), Box::new(Pair(Box::new(Number(15)), Box::new(Pair(Box::new(Number(0)), Box::new(Number(13)))))))), Box::new(Pair(Box::new(Number(1)), Box::new(Number(1)))));

        println!("2a: {:?}", n1);
        println!("2e: {:?}", expected);

        assert_eq!(n1, expected);
    }

    #[test]
    fn test_reduce() {
        let mut n1 = parse_snailfish_number("[[[[[4,3],4],4],[7,[[8,4],9]]],[1,1]]");
        reduce(&mut n1);
        let expected = parse_snailfish_number("[[[[0,7],4],[[7,8],[6,0]]],[8,1]]");
        assert_eq!(n1, expected);
    }

    #[test]
    fn test_total() {
        let input = "[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
[[[5,[2,8]],4],[5,[[9,9],0]]]
[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
[[[[5,4],[7,7]],8],[[8,3],8]]
[[9,3],[[9,9],[6,[4,9]]]]
[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]";

        let res = total_part1(input);
        assert_eq!(res, 4140)
    }

    #[test]
    fn test_total2() {
        let n0 = parse_snailfish_number("[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]");
        let n1 = parse_snailfish_number("[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]");
        let mut sum = SnailfishNumber::Pair(Box::new(n0), Box::new(n1));
        reduce(&mut sum);
        println!("{:?}", sum);
        let mag = magnitude(&sum);
        println!("{mag}");

        let input = "[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
[[[5,[2,8]],4],[5,[[9,9],0]]]
[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
[[[[5,4],[7,7]],8],[[8,3],8]]
[[9,3],[[9,9],[6,[4,9]]]]
[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]";

        let res = total_part2(input);
        assert_eq!(res, 3993);
    }
}
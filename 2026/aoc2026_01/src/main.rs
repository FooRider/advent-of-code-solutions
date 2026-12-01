use std::cmp::Reverse;
use std::collections::{HashMap, BinaryHeap};

fn main() {
    let input = parse(include_str!("../input.txt"));
    let p1 = part1(&input);
    println!("Part 1: {p1}");
    let p2 = part2(&input);
    println!("Part 2: {p2}");
}

fn parse(input: &str) -> Vec<i32> {
    input.lines()
        .map(|l| l.trim().parse().unwrap())
        .collect()
}

fn compute_counts(input: &Vec<i32>) -> HashMap<i32, usize> {
    let mut counts: HashMap<i32, usize> = HashMap::new();

    for n in input {
        *counts.entry(*n).or_insert(0) += 1;
    }

    counts
}

fn part1(input: &Vec<i32>) -> usize {
    let counts = compute_counts(input);

    let mut heap: BinaryHeap<(usize, i32)> = BinaryHeap::new();
    for (id, count) in counts {
        heap.push((count, id));
    }

    let (_count0, id0) = heap.pop().unwrap();
    let (_count1, id1) = heap.pop().unwrap();
    let (_count2, id2) = heap.pop().unwrap();

    (id0 * id1 * id2) as usize
}

fn part2(input: &Vec<i32>) -> usize {
    let counts = compute_counts(input);

    let mut heap: BinaryHeap<Reverse<(usize, i32)>> = BinaryHeap::new();
    for (id, count) in counts {
        heap.push(Reverse((count, id)));
    }

    let Reverse((_count0, id0)) = heap.pop().unwrap();
    let Reverse((_count1, id1)) = heap.pop().unwrap();
    let Reverse((_count2, id2)) = heap.pop().unwrap();

    (id0 * id1 * id2) as usize
}

#[cfg(test)]
mod test {
    use crate::{parse, part1, part2};

    #[test]
    fn test_part1() {
        let input = parse(include_str!("../input-sample.txt"));
        let res = part1(&input);
        assert_eq!(res, 186276);
    }

    #[test]
    fn test_part2() {
        let input = parse(include_str!("../input-sample.txt"));
        let res = part2(&input);
        assert_eq!(res, 193050);
    }
}

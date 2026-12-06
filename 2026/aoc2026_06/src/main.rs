use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

type NodeKey = usize;
type Edge = (NodeKey, NodeKey);
type Graph = HashMap<NodeKey, Vec<Edge>>;

fn main() {
    let graph = parse(include_str!("../input.txt"));
    let p1 = part1(&graph);
    println!("Part 1: {p1}");
}

fn parse_line(line: &str) -> Vec<Edge> {
    let (ida, ids) = line.split_once('-').unwrap();
    let ida: NodeKey = ida.parse().unwrap();
    let ids: Vec<NodeKey> = ids.split(',').map(|s| s.parse().unwrap()).collect();

    ids.iter().flat_map(|&id| vec![(ida, id), (id, ida)]).collect()
}

fn parse(input: &str) -> Graph {
    let mut res = HashMap::new();
    for line in input.lines() {
        for (a, b) in parse_line(line) {
            let edges = res.entry(a).or_insert(vec![]);
            edges.push((a, b));
        }
    }

    res
}

fn find_circumference(graph: &Graph) -> Vec<NodeKey> {
    let mut res = Vec::new();
    for (id, edges) in graph {
        if edges.len() < 4 {
            res.push(*id);
        }
    }

    res
}

fn breadth_first(initial: Vec<NodeKey>, graph: &Graph) -> NodeKey {
    let mut queue: BinaryHeap<Reverse<(usize, NodeKey)>> = BinaryHeap::new();
    let mut visited: HashSet<NodeKey> = HashSet::new();
    for id in initial {
        queue.push(Reverse((0, id)));
    }

    let mut last_node_id: Option<NodeKey> = None;
    while let Some(Reverse((distance, id))) = queue.pop() {
        if visited.contains(&id) { continue; }
        visited.insert(id);

        for (id1, id2) in graph.get(&id).unwrap() {
            assert_eq!(*id1, id);
            if visited.contains(id2) { continue; }
            queue.push(Reverse((distance + 1, *id2)));
        }

        last_node_id = Some(id);
    }

    last_node_id.unwrap()
}

fn part1(graph: &Graph) -> NodeKey {
    let circumference = find_circumference(graph);
    let last = breadth_first(circumference, graph);
    last
}

#[cfg(test)]
mod test {
    use crate::*;

    const TEST_INPUT: &str = include_str!("../input-sample.txt");

    #[test]
    fn test_circumference() {
        let graph = parse(TEST_INPUT);
        let cns = find_circumference(&graph);
        assert_eq!(8, cns.len());
        assert!(cns.contains(&4));
        assert!(cns.contains(&9));
        assert!(cns.contains(&2));
        assert!(cns.contains(&1));
        assert!(cns.contains(&5));
        assert!(cns.contains(&3));
        assert!(cns.contains(&8));
        assert!(cns.contains(&7));
    }

    #[test]
    fn test_part1() {
        assert_eq!(6, part1(&parse(TEST_INPUT)))
    }
}
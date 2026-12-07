use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

type NodeKey = usize;
type Edge = (NodeKey, NodeKey);
type Graph = HashMap<NodeKey, Vec<Edge>>;

fn main() {
    let graph = parse(include_str!("../input.txt"));
    let p1 = part1(&graph);
    println!("Part 1: {p1}");

    let p2 = part2(&graph, &2026, &1, &2, &3, (47, 30), (29, 59), (56, 35));
    println!("Part 2: {},{}", p2.0, p2.1); // 29,38 wrong answer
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
    let mut queue: VecDeque<(usize, NodeKey)> = VecDeque::new();
    let mut visited: HashSet<NodeKey> = HashSet::new();
    for id in initial {
        queue.push_back((0, id));
    }

    let mut last_node_id: Option<NodeKey> = None;
    while let Some((distance, id)) = queue.pop_front() {
        if visited.contains(&id) { continue; }
        visited.insert(id);

        for (id1, id2) in graph.get(&id).unwrap() {
            assert_eq!(*id1, id);
            if visited.contains(id2) { continue; }
            queue.push_back((distance + 1, *id2));
        }

        last_node_id = Some(id);
    }

    last_node_id.unwrap()
}

fn breadth_first_target(initial: &NodeKey, graph: &Graph, target: &NodeKey) -> usize {
    let res = bfs(
        initial,
        graph,
        |(_distance, id)| id == target,
        |(_distance, id)| id == target
    );
    res.first().unwrap().0
}

fn bfs(
    initial: &NodeKey,
    graph: &Graph,
    include: impl Fn((usize, &NodeKey)) -> bool,
    stop: impl Fn((usize, &NodeKey)) -> bool)
    -> Vec<(usize, NodeKey)> {
    let mut queue: VecDeque<(usize, NodeKey)> = VecDeque::new();
    let mut visited: HashSet<NodeKey> = HashSet::new();
    let mut result = Vec::new();
    queue.push_back((0, *initial));

    while let Some((distance, id)) = queue.pop_front() {
        if include((distance, &id)) { result.push((distance, id)); }
        if stop((distance, &id)) { break; }

        if visited.contains(&id) { continue; }
        visited.insert(id);

        for (id1, id2) in graph.get(&id).unwrap() {
            assert_eq!(*id1, id);
            if visited.contains(id2) { continue; }
            queue.push_back((distance + 1, *id2));
        }
    }

    result
}

type Point = (usize, usize);

fn part1(graph: &Graph) -> NodeKey {
    let circumference = find_circumference(graph);
    let last = breadth_first(circumference, graph);
    last
}

fn part2(graph: &Graph, search_id: &NodeKey, n1: &NodeKey, n2: &NodeKey, n3: &NodeKey, pn1: Point, pn2: Point, pn3: Point) -> Point {
    let corners: Vec<NodeKey> = graph.iter().filter_map(|(id, edges)|
        if edges.len() == 2 {
            Some(*id)
        } else {
            None
        }
    ).collect();

    let [c1, c2, c3, c4] = corners[..] else { panic!("Could not find corners"); };

    let distances: HashMap<NodeKey, HashMap<NodeKey, usize>> = vec![c1, c2, c3, c4].iter().map(|c|
        (
            *c,
            bfs(&c, graph,
                |(_distance, id)| { *id == c1 || *id == c2 || *id == c3 || *id == c4 || id == n1 || id == n2 || id == n3 || id == search_id },
                |_| false
            ).iter().map(|(distance, key)| (*key, *distance)).collect()
        ))
        .collect();

    let dc1c2 = distances.get(&c1).unwrap().get(&c2).unwrap();
    let dc1c3 = distances.get(&c1).unwrap().get(&c3).unwrap();
    let dc1c4 = distances.get(&c1).unwrap().get(&c4).unwrap();
    let side_length = *vec![dc1c2, dc1c3, dc1c4].iter().min().unwrap();
    println!("Side length: {side_length}");

    for c00 in [c1, c2, c3, c4] {
        for c10 in [c1, c2, c3, c4] {
            if distances.get(&c00).unwrap().get(&c10).unwrap() != side_length { continue; }

            let mut diffs: Vec<(i32, i32)> = Vec::new();
            for (n, (nx, ny)) in [(n1, pn1), (n2, pn2), (n3, pn3)] {
                let (x, y) = get_xy(*distances.get(&c00).unwrap().get(n).unwrap(), *distances.get(&c10).unwrap().get(n).unwrap(), *side_length);
                let diff = (nx as i32 - x as i32, ny as i32 - y as i32);
                //println!("Pos of {n} from c1 c2: {x},{y}\t\t diff {}, {}", diff.0, diff.1);
                diffs.push(diff);
            }
            let [d1, d2, d3] = diffs[..] else { panic!() };

            if d1 == d2 && d2 == d3 {
                println!("Left top is {c00} at ({}, {})", d1.0, d1.1);

                let (x, y) = get_xy(*distances.get(&c00).unwrap().get(search_id).unwrap(), *distances.get(&c10).unwrap().get(search_id).unwrap(), *side_length);
                let x = ((x as i32) + d1.0) as usize;
                let y = ((y as i32) + d1.1) as usize;
                return (x, y);
            }
        }
    }

    panic!("Solution not found");

    fn get_xy(distance_from_00: usize, distance_from_10: usize, side_length: usize) -> (usize, usize) {
        let y = (distance_from_00 + distance_from_10 - side_length) / 2;
        let x = distance_from_00 - y;
        (x, y)
    }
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

    #[test]
    fn test_find_distance() {
        let graph = parse(TEST_INPUT);

        assert_eq!(2, breadth_first_target(&6, &graph, &4));
        assert_eq!(1, breadth_first_target(&6, &graph, &1));
        assert_eq!(2, breadth_first_target(&6, &graph, &7));

        assert_eq!(3, breadth_first_target(&1, &graph, &7));
        assert_eq!(4, breadth_first_target(&4, &graph, &7));
    }

    #[test]
    fn test_part2() {
        let graph = parse(TEST_INPUT);
        let p = part2(&graph, &7, &1, &2, &3, (11, 20), (10, 22), (12, 20));
        assert_eq!((12, 22), p);
    }
}
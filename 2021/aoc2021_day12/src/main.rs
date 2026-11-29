use std::collections::HashMap;

type NodeKey = str;
struct Node<'a> {
    neighbors: Vec<&'a NodeKey>,
    is_small: bool
}
type Graph<'a> = HashMap<&'a NodeKey, Node<'a>>;

fn main() {
    let input = include_str!("../input.txt");
    //let input = include_str!("../input_sample1.txt");
    //let input = include_str!("../input_sample2.txt");
    //let input = include_str!("../input_sample3.txt");

    let mut graph = Graph::new();

    for (a, b) in input.lines().map(|line| line.split_once('-').unwrap()) {
        let a_is_small = a.to_lowercase() == a;
        let na = graph.entry(a).or_insert_with(|| Node { is_small: a_is_small, neighbors: vec![b] });
        if !na.neighbors.contains(&b) { na.neighbors.push(&b); }

        let b_is_small = b.to_lowercase() == b;
        let nb = graph.entry(b).or_insert_with(|| Node { is_small: b_is_small, neighbors: vec![a] });
        if !nb.neighbors.contains(&a) { nb.neighbors.push(&a); }
    }

    let graph = graph;

    let num_ways_from_start_to_end = depth_first_count(&vec!["start"], &graph, can_visit_part1);
    println!("Part 1: {num_ways_from_start_to_end}");

    let num_ways_from_start_to_end = depth_first_count(&vec!["start"], &graph, can_visit_part2);
    println!("Part 2: {num_ways_from_start_to_end}");
}

fn can_visit_part1(neighbor_key: &NodeKey, neighbor_node: &Node, path_so_far: &Vec<&NodeKey>, _graph: &Graph) -> bool {
    !neighbor_node.is_small || !path_so_far.contains(&neighbor_key)
}

fn can_visit_part2(neighbor_key: &NodeKey, neighbor_node: &Node, path_so_far: &Vec<&NodeKey>, graph: &Graph) -> bool {
    if !neighbor_node.is_small { return true; }
    if !path_so_far.contains(&neighbor_key) { return true; }
    if neighbor_key == "start" { return false; }

    for i in 0..path_so_far.len() {
        if !graph[path_so_far[i]].is_small { continue; }
        for j in (i+1)..path_so_far.len() {
            if path_so_far[i] == path_so_far[j]
                { return false } // another small node was visited twice already
        }
    }

    true
}

fn depth_first_count(path_so_far: &Vec<&NodeKey>, graph: &Graph, can_visit: fn(&NodeKey, &Node, &Vec<&NodeKey>, &Graph) -> bool) -> usize {
    let current_key = *(path_so_far.last().unwrap());
    if current_key == "end" { return 1; }

    let current = graph.get(current_key).unwrap();

    let mut result: usize = 0;

    for neighbor_key in &current.neighbors {
        let neighbor = graph.get(neighbor_key).unwrap();
        if can_visit(neighbor_key, neighbor, path_so_far, graph) {
            let mut path_next = path_so_far.clone();
            path_next.push(neighbor_key);
            result += depth_first_count(&path_next, graph, can_visit);
        }
    }

    result
}

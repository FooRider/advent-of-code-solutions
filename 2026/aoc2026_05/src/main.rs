use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

fn main() {
    let graph = parse(include_str!("../input.txt"));
    let p1 = part1(&graph);
    println!("Part 1: {p1}");

    let p2 = part2(&graph);
    println!("Part 2: {p2}");
}


pub enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    ToOctal,
    Backspace
}

type Graph = Vec<Button>;

type State = i64;

pub trait StateButton {
    fn apply(&self, button: &Button) -> Self;
    fn is_valid(&self) -> bool;
}

impl StateButton for State {
    fn apply(&self, button: &Button) -> Self {
        match button {
            Button::Append(v) => self * 10 + v,
            Button::Multiply(v) => self * v,
            Button::Divide(v) => self / v,
            Button::Replace(v1, v2) => format!("{self}").replace(format!("{v1}").as_str(), format!("{v2}").as_str()).parse().unwrap(),
            Button::ToOctal => to_strange_octal(self),
            Button::Backspace => self / 10
        }
    }

    fn is_valid(&self) -> bool {
        *self < 10000i64
    }
}

fn to_strange_octal(state: &State) -> State {
    match state {
        0 => 0,
        state => {
            let octal_digit = state & 0x7;
            let rest = state >> 3;
            octal_digit + 10 * to_strange_octal(&rest)
        }
    }
}

pub trait GraphNode<T> : Sized {
    fn edges(&self, graph: &T) -> Vec<Self>;
}

impl GraphNode<Graph> for State {
    fn edges(&self, graph: &Graph) -> Vec<Self> {
        graph.iter().map(move |btn| self.apply(btn)).collect()
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split(' ')
        .filter_map(parse_button)
        .collect()
}

fn parse_button(input: &str) -> Option<Button> {
    let content = input.trim_matches(['[',']']);
    let chars: Vec<char> = content.chars().into_iter().collect();

    if chars[0] == '*' { return Some(Button::Multiply(content[1..=1].parse().unwrap())); }
    if chars[0] == '/' { return Some(Button::Divide(content[1..=1].parse().unwrap())); }
    if content == "oct" { return Some(Button::ToOctal); }
    if content == "bksp" { return Some(Button::Backspace); }
    if let Some((a, b)) = content.split_once("->") { return Some(Button::Replace(a.parse().unwrap(), b.parse().unwrap())); }
    return Some(Button::Append(content.parse().unwrap()));
}

fn breadth_first(initial: &State, graph: &Graph, max_steps: usize) -> HashSet<State> {
    let mut queue: BinaryHeap<Reverse<(usize, State)>> = BinaryHeap::new();
    queue.push(Reverse((0, *initial)));

    let mut visited: HashSet<State> = HashSet::new();
    while let Some(Reverse((step_count, state))) = queue.pop() {
        if step_count > max_steps { continue; }
        if visited.contains(&state) { continue; }
        visited.insert(state);

        if step_count < max_steps {
            for neighbor in state.edges(graph) {
                if neighbor.is_valid() && !visited.contains(&neighbor) {
                    queue.push(Reverse((step_count + 1, neighbor)));
                }
            }
        }
    }

    visited
}

fn part1(graph: &Graph) -> usize {
    let states = breadth_first(&0, graph, 3);
    states.iter().map(|s| *s as usize).sum()
}

fn part2(graph: &Graph) -> usize {
    let states = breadth_first(&0, graph, usize::MAX);
    states.iter().map(|s| *s as usize).sum()
}

#[cfg(test)]
mod test {
    use crate::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test1() {
        let graph = parse(INPUT);

        let a = breadth_first(&0, &graph, 0);
        assert_eq!(a.len(), 1);
        assert!(a.contains(&0));

        let a = breadth_first(&0, &graph, 1);
        assert_eq!(a.len(), 2);
        assert!(a.contains(&0));
        assert!(a.contains(&9));

        let a = breadth_first(&0, &graph, 2);
        assert_eq!(a.len(), 6);
        assert!(a.contains(&0));
        assert!(a.contains(&9));
        assert!(a.contains(&99));
        assert!(a.contains(&81));
        assert!(a.contains(&4));
        assert!(a.contains(&11));

        let a = breadth_first(&12, &graph, 1);
        assert_eq!(a.len(), 7);
        assert!(a.contains(&12));
        assert!(a.contains(&129));
        assert!(a.contains(&108));
        assert!(a.contains(&6));
        assert!(a.contains(&92));
        assert!(a.contains(&14));
        assert!(a.contains(&1));

    }

    #[test]
    fn test_part1() {
        assert_eq!(4268, part1(&parse(INPUT)));
    }

    #[test]
    fn test_part2() {
        assert_eq!(35332647, part2(&parse(INPUT)));
    }
}
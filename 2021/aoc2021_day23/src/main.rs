use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use crate::Amphipod::{Amber, Bronze, Copper, Desert};

#[derive(PartialEq, Clone, PartialOrd, Eq, Ord, Hash, Debug, Copy)]
enum Amphipod {
    Amber,
    Bronze,
    Copper,
    Desert
}

#[derive(PartialEq, Clone, PartialOrd, Eq, Ord, Hash, Debug)]
struct State {
    positions: [Option<Amphipod>; 19]
    //  0  1  2  3  4  5  6  7  8  9  10
    //       11    12    13    14
    //       15    16    17    18
}

impl State {
    fn distance(pos1: u8, pos2: u8) -> usize
    {
        if pos1 == pos2 { return 0; }
        if pos1 < 11 && pos2 < 11 { return ((pos1 as i32) - (pos2 as i32)).abs() as usize; }
        if pos1 > pos2 { return Self::distance(pos2, pos1); }
        if pos2 > 14 { return Self::distance(pos1, pos2 - 4) + 1; }
        match pos2 {
            11 => { Self::distance(2, pos1) + 1 }
            12 => { Self::distance(4, pos1) + 1 }
            13 => { Self::distance(6, pos1) + 1 }
            14 => { Self::distance(8, pos1) + 1 }
            _ => panic!("Unexpected position")
        }
    }

    fn positions_of(&self, a: Amphipod) -> Vec<u8> {
        (0u8..19).filter(move |i| self.positions[*i as usize] == Some(a)).collect()
    }

    fn min_possible_price(&self, other: &State) -> usize {
        let a = min_distances(self.positions_of(Amber), other.positions_of(Amber));
        let b = min_distances(self.positions_of(Bronze), other.positions_of(Bronze));
        let c = min_distances(self.positions_of(Copper), other.positions_of(Copper));
        let d = min_distances(self.positions_of(Desert), other.positions_of(Desert));

        return a * Self::price(&Amber) + b * Self::price(&Bronze) + c * Self::price(&Copper) + d * Self::price(&Desert);

        fn min_distances(a1: Vec<u8>, a2: Vec<u8>) -> usize {
            let [a11, a12] = a1[..] else { panic!("Invalid state"); };
            let [a21, a22] = a2[..] else { panic!("Invalid state"); };

            (State::distance(a11, a21) + State::distance(a12, a22)).min(State::distance(a11, a22) + State::distance(a12, a21))
        }
    }

    fn neighbors(pos: usize) -> Vec<usize> {
        match pos {
            0 => vec![1],
            1 => vec![0, 2],
            2 => vec![1, 3, 11],
            3 => vec![2, 4],
            4 => vec![3, 5, 12],
            5 => vec![4, 6],
            6 => vec![5, 7, 13],
            7 => vec![6, 8],
            8 => vec![7, 9, 14],
            9 => vec![8, 10],
            10 => vec![9],
            11 => vec![2, 15],
            12 => vec![4, 16],
            13 => vec![6, 17],
            14 => vec![8, 18],
            15 => vec![11],
            16 => vec![12],
            17 => vec![13],
            18 => vec![14],
            _ => panic!()
        }
    }

    fn price(a: &Amphipod) -> usize {
        match a {
            Amphipod::Amber => 1,
            Amphipod::Bronze => 10,
            Amphipod::Copper => 100,
            Amphipod::Desert => 1000
        }
    }

    fn edges(&self) -> Vec<(usize, State)> {
        let mut res: Vec<(usize, State)> = Vec::new();

        for i in 0..19 {
            if let Some(a) = &self.positions[i] {
                let price = State::price(&a);
                for n in Self::neighbors(i) {
                    if i < 11 && n >= 11 { // entering home
                        if a == &Amber && n != 11 { continue; }
                        if a == &Bronze && n != 12 { continue; }
                        if a == &Copper && n != 13 { continue; }
                        if a == &Desert && n != 14 { continue; }
                    }

                    if self.positions[n] == None {
                        let mut new_state = self.clone();
                        new_state.positions[i] = None;
                        new_state.positions[n] = Some(a.clone());
                        res.push((price, new_state));
                    }
                }
            }
        }

        res
    }

    fn parse(input: &str) -> State {
        let mut res = State {
            positions: std::array::from_fn(|_| None)
        };

        let mut idx: usize = 0;
        for ch in input.chars() {
            match ch {
                '.' => { res.positions[idx] = None; },
                'A' => { res.positions[idx] = Some(Amber); },
                'B' => { res.positions[idx] = Some(Bronze); },
                'C' => { res.positions[idx] = Some(Copper); },
                'D' => { res.positions[idx] = Some(Desert); },
                _ => continue
            }
            idx += 1;
        }

        res
    }

    fn to_char(v: &Option<Amphipod>) -> char {
        match v {
            None => '.',
            Some(Amphipod::Amber) => 'A',
            Some(Amphipod::Bronze) => 'B',
            Some(Amphipod::Copper) => 'C',
            Some(Amphipod::Desert) => 'D'
        }
    }

    fn print(&self) {
        println!("#############");
        print!("#");
        for i in 0..11 {
            print!("{}", Self::to_char(&self.positions[i]))
        }
        println!("#");
        println!("###{}#{}#{}#{}###",
                 Self::to_char(&self.positions[11]),
                 Self::to_char(&self.positions[12]),
                 Self::to_char(&self.positions[13]),
                 Self::to_char(&self.positions[14]));
        println!("  #{}#{}#{}#{}#",
                 Self::to_char(&self.positions[15]),
                 Self::to_char(&self.positions[16]),
                 Self::to_char(&self.positions[17]),
                 Self::to_char(&self.positions[18]));
        println!("  #########")
    }
}

fn breadth_first(initial: &State, target: &State) -> Option<usize> {
    let mut queue: BinaryHeap<Reverse<(usize, usize, State)>> = BinaryHeap::new();
    let mut visited: HashMap<State, usize> = HashMap::new();
    queue.push(Reverse((0, 0, initial.clone())));

    while let Some(Reverse((_min_possible_price, price, state))) = queue.pop() {
        if let Some(visited_price) = visited.get(&state) && *visited_price <= price {
            continue;
        }

        //print!("{price}\t");
        //state.print();
        //println!();

        if target == &state {
            return Some(price);
        }

        for (p, n) in state.edges() {
            if let Some(actual_price_of_n) = visited.get(&n)
                && *actual_price_of_n <= price + p {
                continue;
            }

            let min_possible_price_to_target = price + n.min_possible_price(target);
            queue.push(Reverse((min_possible_price_to_target, price + p, n)));
        }

        visited.insert(state, price);
    }

    None
}

fn main() {
    let initial = State::parse(include_str!("../input.txt"));
    //let initial = State::parse(include_str!("../input-sample.txt"));
    let target = State::parse("........... ABCD ABCD");
    let p1 = breadth_first(&initial, &target).unwrap();
    println!("Part 1: {p1}");
}

#[cfg(test)]
mod test {
    use crate::{breadth_first, State};

    #[test]
    fn test_parse() {
        let s = State::parse(include_str!("../input-sample.txt"));
        s.print();
    }

    #[test]
    fn test_part1() {
        let initial = State::parse(include_str!("../input-sample.txt"));
        let target = State::parse("........... ABCD ABCD");
        let res = breadth_first(&initial, &target);
        assert_eq!(res, Some(12521));
    }
}
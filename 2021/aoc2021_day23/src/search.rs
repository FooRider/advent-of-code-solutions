use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;
use crate::{Amphipod};
use crate::Amphipod::{Amber, Bronze, Copper, Desert};
use crate::state1::State1;

pub trait SearchState: Clone + Eq + Ord + Hash {
    const POSITION_COUNT: u8;

    fn get_position(&self, pos: u8) -> Option<Amphipod>;
    fn set_position(&mut self, pos: u8, a: Option<Amphipod>);

    fn neighbors(pos: u8) -> Vec<u8>;
    fn distance(pos1: u8, pos2: u8) -> usize;
    fn parse(input: &str) -> Self;
    fn print(&self);

    fn positions_of(&self, a: Amphipod) -> Vec<u8> {
        (0u8..Self::POSITION_COUNT).filter(move |i| self.get_position(*i) == Some(a)).collect()
    }

    fn min_possible_price(&self, other: &Self) -> usize {
        let a = min_distances(self.positions_of(Amber), other.positions_of(Amber));
        let b = min_distances(self.positions_of(Bronze), other.positions_of(Bronze));
        let c = min_distances(self.positions_of(Copper), other.positions_of(Copper));
        let d = min_distances(self.positions_of(Desert), other.positions_of(Desert));

        return a * Amber.price() + b * Bronze.price() + c * Copper.price() + d * Desert.price();

        fn min_distances(a1: Vec<u8>, a2: Vec<u8>) -> usize {
            let [a11, a12] = a1[..] else { panic!("Invalid state"); };
            let [a21, a22] = a2[..] else { panic!("Invalid state"); };

            (State1::distance(a11, a21) + State1::distance(a12, a22)).min(State1::distance(a11, a22) + State1::distance(a12, a21))
        }
    }

    fn edges(&self) -> Vec<(usize, Self)> {
        let mut res: Vec<(usize, Self)> = Vec::new();

        for i in 0..Self::POSITION_COUNT {
            if let Some(a) = &self.get_position(i) {
                let price = a.price();
                for n in Self::neighbors(i) {
                    if i < 11 && n >= 11 { // entering home
                        if a == &Amber && n != 11 { continue; }
                        if a == &Bronze && n != 12 { continue; }
                        if a == &Copper && n != 13 { continue; }
                        if a == &Desert && n != 14 { continue; }
                    }

                    if self.get_position(n as u8) == None {
                        let mut new_state = self.clone();
                        new_state.set_position(i, None);
                        new_state.set_position(n, Some(a.clone()));
                        res.push((price, new_state));
                    }
                }
            }
        }

        res
    }
}

pub fn breadth_first<S: SearchState>(initial: &S, target: &S) -> Option<usize> {
    let mut queue: BinaryHeap<Reverse<(usize, usize, S)>> = BinaryHeap::new();
    let mut visited: HashMap<S, usize> = HashMap::new();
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

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::Hash;
use crate::{Amphipod};
use crate::Amphipod::{Amber, Bronze, Copper, Desert};

pub trait SearchState: Clone + Eq + Ord + Hash {
    const POSITION_COUNT: u8;

    fn get_position(&self, pos: u8) -> Option<Amphipod>;
    fn set_position(&mut self, pos: u8, a: Option<Amphipod>);

    fn neighbors(pos: u8) -> Vec<u8>;
    fn min_distance_sum(a1: Vec<u8>, a2: Vec<u8>) -> usize;
    //fn distance(pos1: u8, pos2: u8) -> usize;
    fn parse(input: &str) -> Self;
    fn room_could_be_entered(&self, a: &Amphipod) -> bool;
    fn is_room_settled_including(&self, pos: &u8) -> bool;
    fn print(&self);

    fn positions_of(&self, a: Amphipod) -> Vec<u8> {
        (0u8..Self::POSITION_COUNT).filter(move |i| self.get_position(*i) == Some(a)).collect()
    }

    fn min_possible_price(&self, other: &Self) -> usize {
        let a = Self::min_distance_sum(self.positions_of(Amber), other.positions_of(Amber));
        let b = Self::min_distance_sum(self.positions_of(Bronze), other.positions_of(Bronze));
        let c = Self::min_distance_sum(self.positions_of(Copper), other.positions_of(Copper));
        let d = Self::min_distance_sum(self.positions_of(Desert), other.positions_of(Desert));

        return a * Amber.price() + b * Bronze.price() + c * Copper.price() + d * Desert.price();
    }

    fn get_valid_destinations(&self, position: u8) -> Vec<(u8, usize)> {
        if let Some(a) = self.get_position(position)
        {
            let first_room_pos = match a {
                Amphipod::Amber => 11u8,
                Amphipod::Bronze => 12u8,
                Amphipod::Copper => 13u8,
                Amphipod::Desert => 14u8
            };

            if position < 11 { // is in hall, can only go to rooms
                if !self.room_could_be_entered(&a) {
                    return vec![];
                } else {
                    let accessible = self.get_physically_accessible_positions(position);
                    let deepest_position_in_room = accessible.into_iter()
                        .filter(|(pos, _distance)| *pos >= 11u8 && (pos + 4 - first_room_pos) % 4 == 0)
                        .max_by_key(|(pos, _distance)| *pos);;
                    if let Some(deepest_position_in_room) = deepest_position_in_room {
                        return vec![deepest_position_in_room];
                    } else {
                        return vec![];
                    }
                }
            } else {


                let accessible = self.get_physically_accessible_positions(position);
                return accessible.into_iter()
                    .filter(|(pos, _distance)| *pos < 11u8 && *pos != 2 && *pos != 4 && *pos != 6 && *pos != 8)
                    .collect();
            }
        }
        panic!();
    }

    fn get_physically_accessible_positions(&self, position: u8) -> Vec<(u8, usize)> {
        let mut possible_positions: Vec<(u8, usize)> = Vec::new();
        let mut visited: HashSet<u8> = HashSet::new();
        let mut queue: BinaryHeap<Reverse<(usize, u8)>> = BinaryHeap::new();
        queue.push(Reverse((0, position)));
        while let Some(Reverse((distance, pos))) = queue.pop() {
            if visited.contains(&pos) { continue; }
            visited.insert(pos);
            possible_positions.push((pos, distance));
            for npos in Self::neighbors(pos) {
                if self.get_position(npos) == None {
                    queue.push(Reverse((distance + 1, npos)));
                }
            }
        }
        possible_positions
    }

    fn edges(&self) -> Vec<(usize, Self)> {
        let mut res: Vec<(usize, Self)> = Vec::new();

        for i in 0..Self::POSITION_COUNT {
            if let Some(a) = &self.get_position(i) {
                if i >= 11 && self.is_room_settled_including(&i) { continue; }

                let unit_price = a.price();
                let destinations = &self.get_valid_destinations(i);
                for (dpos, distance) in destinations {
                    let mut new_state = self.clone();
                    new_state.set_position(i, None);
                    new_state.set_position(*dpos, Some(a.clone()));
                    res.push((distance * unit_price, new_state));
                }

                // for n in Self::neighbors(i) {
                //     if i < 11 && n >= 11 { // entering home
                //         if a == &Amber && n != 11 { continue; }
                //         if a == &Bronze && n != 12 { continue; }
                //         if a == &Copper && n != 13 { continue; }
                //         if a == &Desert && n != 14 { continue; }
                //
                //         if !self.room_could_be_entered(a) { continue; }
                //     }
                //
                //     if self.get_position(n as u8) == None {
                //         let mut new_state = self.clone();
                //         new_state.set_position(i, None);
                //         new_state.set_position(n, Some(a.clone()));
                //         res.push((price, new_state));
                //     }
                // }
            }
        }

        res
    }
}

pub fn a_star<S: SearchState>(initial: &S, target: &S) -> Option<usize> {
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

            let min_possible_price_to_target = price + p + n.min_possible_price(target);
            queue.push(Reverse((min_possible_price_to_target, price + p, n)));
        }

        visited.insert(state, price);
    }

    None
}

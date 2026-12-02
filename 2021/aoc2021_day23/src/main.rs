mod search;
pub mod state1;
pub mod state2;

use std::hash::Hash;
use crate::search::{SearchState, breadth_first};
use crate::state1::State1;
use crate::Amphipod::{Amber, Bronze, Copper, Desert};


#[derive(PartialEq, Clone, PartialOrd, Eq, Ord, Hash, Debug, Copy)]
enum Amphipod {
    Amber,
    Bronze,
    Copper,
    Desert
}

impl Amphipod {
    fn price(&self) -> usize {
        match &self {
            Amber => 1,
            Bronze => 10,
            Copper => 100,
            Desert => 1000
        }
    }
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

fn main() {
    let initial = State1::parse(include_str!("../input.txt"));
    //let initial = State::parse(include_str!("../input-sample.txt"));
    let target = State1::parse("........... ABCD ABCD");
    let p1 = breadth_first(&initial, &target).unwrap();
    println!("Part 1: {p1}");
}


#[derive(PartialEq, Clone, PartialOrd, Eq, Ord, Hash, Debug)]
struct State2 {
    positions: [Option<Amphipod>; 27]
    //  0  1  2  3  4  5  6  7  8  9  10
    //       11    12    13    14
    //       15    16    17    18
    //       19    20    21    22
    //       23    24    25    26
}

impl State2 {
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
}



#[cfg(test)]
mod test {
    use crate::{breadth_first, State1, SearchState};

    #[test]
    fn test_parse() {
        let s = State1::parse(include_str!("../input-sample.txt"));
        s.print();
    }

    #[test]
    fn test_part1() {
        let initial = State1::parse(include_str!("../input-sample.txt"));
        let target = State1::parse("........... ABCD ABCD");
        let res = breadth_first(&initial, &target);
        assert_eq!(res, Some(12521));
    }
}

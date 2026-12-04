mod search;
pub mod state1;
pub mod state2;

use std::hash::Hash;
use crate::search::{SearchState, a_star};
use crate::state1::State1;
use crate::Amphipod::{Amber, Bronze, Copper, Desert};
use crate::state2::State2;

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
    let target = State1::parse("........... ABCD ABCD");
    let p1 = a_star(&initial, &target).unwrap();
    println!("Part 1: {p1}");

    let initial = State2::parse_folded(include_str!("../input.txt"));
    let target = State2::parse("........... ABCD ABCD ABCD ABCD");
    let p2 = a_star(&initial, &target).unwrap();
    println!("Part 2: {p2}");
}

#[cfg(test)]
mod test {
    use crate::{a_star, state1::State1, state2::State2, SearchState};

    #[test]
    fn test_parse() {
        let s = State1::parse(include_str!("../input-sample.txt"));
        s.print();
    }

    #[test]
    fn test_part1() {
        let initial = State1::parse(include_str!("../input-sample.txt"));
        let target = State1::parse("........... ABCD ABCD");
        let res = a_star(&initial, &target);
        assert_eq!(res, Some(12521));
    }



    #[test]
    fn test_part2_01() {
        let initial = State2::parse_folded(include_str!("../input-sample.txt"));
        let target = "\
#############
#..........D#
###B#C#B#.###
  #D#C#B#A#
  #D#B#A#C#
  #A#D#C#A#
  #########";
        let target = State2::parse(target);

        let res = a_star(&initial, &target);
        assert_eq!(res, Some(3000));
    }

    #[test]
    fn test_part2_02() {
        let initial = State2::parse_folded(include_str!("../input-sample.txt"));
        let target = "\
#############
#AA.....B.CD#
###.#C#B#.###
  #D#C#B#.#
  #D#B#A#.#
  #A#D#C#.#
  #########";
        let target = State2::parse(target);

        let res = a_star(&initial, &target);
        println!("{:?}", res);
        //assert_eq!(res, Some(3000));
    }

    #[test]
    fn test_part2_03() {
        let initial = State2::parse_folded(include_str!("../input-sample.txt"));
        let target = "........... ABCD ABCD ABCD ABCD";
        let target = State2::parse(target);

        let res = a_star(&initial, &target);
        println!("{:?}", res);
        assert_eq!(res, Some(44169));
    }
}

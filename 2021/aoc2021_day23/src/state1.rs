use crate::{to_char, Amphipod};
use crate::search::SearchState;
use crate::Amphipod::{Amber, Bronze, Copper, Desert};

#[derive(PartialEq, Clone, PartialOrd, Eq, Ord, Hash, Debug)]
pub struct State1 {
    positions: [Option<Amphipod>; State1::POSITION_COUNT as usize]
    //  0  1  2  3  4  5  6  7  8  9  10
    //       11    12    13    14
    //       15    16    17    18
}

impl State1 {
    fn distance(pos1: u8, pos2: u8) -> usize {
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
}

impl SearchState for State1 {
    const POSITION_COUNT: u8 = 19;

    fn get_position(&self, pos: u8) -> Option<Amphipod> {
        self.positions[pos as usize]
    }

    fn set_position(&mut self, pos: u8, a: Option<Amphipod>) {
        self.positions[pos as usize] = a;
    }

    fn room_could_be_entered(&self, a: &Amphipod) -> bool {
        let positions = match &a {
            Amphipod::Amber => [11, 15],
            Amphipod::Bronze => [12, 16],
            Amphipod::Copper => [13, 17],
            Amphipod::Desert => [14, 18]
        };

        for pos in positions {
            let b = self.get_position(pos);
            if b != None && b != Some(*a) { return false; }
        }
        true
    }

    fn is_room_settled_including(&self, pos: &u8) -> bool {
        let desired_amphipod = match (pos - 11) % 4 {
            0 => Amphipod::Amber,
            1 => Amphipod::Bronze,
            2 => Amphipod::Copper,
            3 => Amphipod::Desert,
            _ => panic!()
        };

        let mut pos = *pos;
        while pos < 19 {
            if let Some(a) = self.get_position(pos) {
                if a != desired_amphipod { return false; }
            }
            pos += 4;
        }
        return true;
    }

    fn neighbors(pos: u8) -> Vec<u8> {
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

    fn min_distance_sum(a1: Vec<u8>, a2: Vec<u8>) -> usize {
        let [a11, a12] = a1[..] else { panic!("Invalid state"); };
        let [a21, a22] = a2[..] else { panic!("Invalid state"); };

        (Self::distance(a11, a21) + Self::distance(a12, a22)).min(Self::distance(a11, a22) + Self::distance(a12, a21))
    }

    fn parse(input: &str) -> State1 {
        let mut res = State1 {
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

    fn print(&self) {
        println!("#############");
        print!("#");
        for i in 0..11 {
            print!("{}", to_char(&self.positions[i]))
        }
        println!("#");
        println!("###{}#{}#{}#{}###",
                 to_char(&self.positions[11]),
                 to_char(&self.positions[12]),
                 to_char(&self.positions[13]),
                 to_char(&self.positions[14]));
        println!("  #{}#{}#{}#{}#",
                 to_char(&self.positions[15]),
                 to_char(&self.positions[16]),
                 to_char(&self.positions[17]),
                 to_char(&self.positions[18]));
        println!("  #########")
    }
}
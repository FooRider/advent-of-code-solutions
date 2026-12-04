use crate::{to_char, Amphipod};
use crate::search::SearchState;
use crate::Amphipod::{Amber, Bronze, Copper, Desert};

#[derive(PartialEq, Clone, PartialOrd, Eq, Ord, Hash, Debug)]
pub struct State2 {
    positions: [Option<Amphipod>; State2::POSITION_COUNT as usize]
    //  0  1  2  3  4  5  6  7  8  9  10
    //       11    12    13    14
    //       15    16    17    18
    //       19    20    21    22
    //       23    24    25    26
}

impl State2 {
    pub fn parse_folded(input: &str) -> State2 {
        let mut lines: Vec<&str> = input.lines().collect();
        lines.insert(3, "  #D#C#B#A#");
        lines.insert(4, "  #D#B#A#C#");

        State2::parse(lines.concat().as_str())
    }

    fn distance(pos1: u8, pos2: u8) -> usize
    {
        if pos1 == pos2 { return 0; }
        if pos1 < 11 && pos2 < 11 { return ((pos1 as i32) - (pos2 as i32)).abs() as usize; }
        if pos1 >= 11 && pos2 >= 11 && pos1 % 4 == pos2 % 4 { return (((pos1 as i32) - (pos2 as i32)).abs() / 4) as usize; }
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

    fn permutations4() -> Vec<Vec<usize>> {
        vec![
            vec![0, 1, 2, 3],
            vec![0, 1, 3, 2],
            vec![0, 2, 1, 3],
            vec![0, 2, 3, 1],
            vec![0, 3, 1, 2],
            vec![0, 3, 2, 1],

            vec![1, 0, 2, 3],
            vec![1, 0, 3, 2],
            vec![1, 2, 0, 3],
            vec![1, 2, 3, 0],
            vec![1, 3, 0, 2],
            vec![1, 3, 2, 0],

            vec![2, 0, 1, 3],
            vec![2, 0, 3, 1],
            vec![2, 1, 0, 3],
            vec![2, 1, 3, 0],
            vec![2, 3, 0, 1],
            vec![2, 3, 1, 0],

            vec![3, 0, 1, 2],
            vec![3, 0, 2, 1],
            vec![3, 1, 0, 2],
            vec![3, 1, 2, 0],
            vec![3, 2, 0, 1],
            vec![3, 2, 1, 0],
        ]
    }
}

impl SearchState for State2 {
    const POSITION_COUNT: u8 = 27;

    fn get_position(&self, pos: u8) -> Option<Amphipod> {
        self.positions[pos as usize]
    }

    fn set_position(&mut self, pos: u8, a: Option<Amphipod>) {
        self.positions[pos as usize] = a;
    }

    fn room_could_be_entered(&self, a: &Amphipod) -> bool {
        let positions = match &a {
            Amphipod::Amber => [11, 15, 19, 23],
            Amphipod::Bronze => [12, 16, 20, 24],
            Amphipod::Copper => [13, 17, 21, 25],
            Amphipod::Desert => [14, 18, 22, 26]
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
        while pos < 27 {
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
            15 => vec![11, 19],
            16 => vec![12, 20],
            17 => vec![13, 21],
            18 => vec![14, 22],
            19 => vec![15, 23],
            20 => vec![16, 24],
            21 => vec![17, 25],
            22 => vec![18, 26],
            23 => vec![19],
            24 => vec![20],
            25 => vec![21],
            26 => vec![22],
            _ => panic!()
        }
    }

    fn min_distance_sum(a1: Vec<u8>, a2: Vec<u8>) -> usize {
        let mut min = usize::MAX;
        for p in Self::permutations4() {
            let sum =
                Self::distance(a1[0], a2[p[0]]) +
                Self::distance(a1[1], a2[p[1]]) +
                Self::distance(a1[2], a2[p[2]]) +
                Self::distance(a1[3], a2[p[3]]);
            if sum < min { min = sum; }
        }

        min
    }

    fn parse(input: &str) -> State2 {
        let mut res = State2 {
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
        println!("  #{}#{}#{}#{}#",
                 to_char(&self.positions[19]),
                 to_char(&self.positions[20]),
                 to_char(&self.positions[21]),
                 to_char(&self.positions[22]));
        println!("  #{}#{}#{}#{}#",
                 to_char(&self.positions[23]),
                 to_char(&self.positions[24]),
                 to_char(&self.positions[25]),
                 to_char(&self.positions[26]));
        println!("  #########")
    }
}
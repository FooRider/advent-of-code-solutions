fn main() {
    println!("Hello, world!");
}

fn section1_literal(w: &i64, z: &i64) -> i64 { // inp w
    let mut x = 0i64;                     // mul x 0
    x = x + z;                                 // add x z
    x = x % 26;                                // mod x 26
    let mut z = z / 1;                    // div z 1
    x = x + 13;                                // add x 13
    x = if x == *w { 1 } else { 0 };           // eql x w
    x = if x == 0 { 1 } else { 0 };            // eql x 0
    let mut y = 0;                        // mul y 0
    y = y + 25;                                // add y 25
    y = y * x;                                 // mul y x
    y = y + 1;                                 // add y 1
    z = z * y;                                 // mul z y
    y = 0;                                     // mul y 0
    y = y + w;                                 // add y w
    y = y + 6;                                 // add y 6
    y = y * x;                                 // mul y x
    z = z + y;                                 // add z y

    z
}

// fn section1_shortened(w: &i64, z: &i64, &c2: &i64) -> i64 {
//     let x = if ((*z % 26) + c2) == *w { 1 } else { 0 };
//     z * (25 * x + 1) + ((*w + 6) * x)
// }
//
// // sec1  c1 = 1; c2 = 13; c3 = 6
// // sec2  c1 = 1; c2 = 11; c3 = 6
//
// fn section_universal(&w: &i64, &z: &i64, &c1: &i64, &c2: &i64, &c3: &i64) -> i64 {
//     let x = if (z % 26 + c2) == w { 1 } else { 0 };
//     (z / c1) * (25 * x + 1) + (w + c3) * x
// }

fn section_universal2(w: i64, z: i64, c1: i64, c2: i64, c3: i64) -> i64 {
    if (z % 26 + c2) == w {
        z / c1
    } else {
        (z / c1) * 26 + w + c3
    }
}

fn section(w: i64, z: i64, idx: usize) -> i64 {
    let (c1, c2, c3): (i64, i64, i64) = match idx {
        1 => (1,    13,     6),
        2 => (1,    11,     11),
        3 => (1,    12,     5),
        4 => (1,    10,     6),
        5 => (1,    14,     8),
        6 => (26,   -1,     14),
        7 => (1,    14,     9),
        8 => (26,   -16,    4),
        9 => (26,   -8,     7),
        10 => (1,   12,     13),
        11 => (26,  -16,    11),
        12 => (26,  -13,    11),
        13 => (26,  -6,     6),
        14 => (26,  -6,     1),
        _ => panic!()
    };

    section_universal2(w, z, c1, c2, c3)
}

fn section_universal3(w: i64, z: i64, c1: i64, c2: i64, c3: i64) -> i64 {
    if (z % 26 + c2) == w {
        z / c1
    } else {
        (z / c1) * 26 + w + c3
    }
}

fn section3(w: i64, z: i64, idx: usize) -> i64 {
    let (c1, c2, c3): (i64, i64, i64) = match idx {
        1 => (1,    13,     6),
        2 => (1,    11,     11),
        3 => (1,    12,     5),
        4 => (1,    10,     6),
        5 => (1,    14,     8),
        6 => (26,   -1,     14),
        7 => (1,    14,     9),
        8 => (26,   -16,    4),
        9 => (26,   -8,     7),
        10 => (1,   12,     13),
        11 => (26,  -16,    11),
        12 => (26,  -13,    11),
        13 => (26,  -6,     6),
        14 => (26,  -6,     1),
        _ => panic!()
    };

    section_universal3(w, z, c1, c2, c3)
}

#[cfg(test)]
mod test {
    use crate::{section, section1_literal, section3};

    #[test]
    fn test_s1() {
        for w in 1i64..=9i64 {
            for z in 0i64..1024000i64 {
                // assert_eq!(section1_literal(&w, &z), section1_shortened(&w, &z, &13i64));
                // assert_eq!(section1_literal(&w, &z), section_universal(&w, &z, &1, &13, &6));
                // assert_eq!(section1_literal(&w, &z), section_universal2(&w, &z, &1, &13, &6));
                assert_eq!(section1_literal(&w, &z), section(w, z, 1));
            }
        }
    }

    #[test]
    fn test_s3() {
        for w in 1i64..=9i64 {
            for z in 0i64..1024000i64 {
                for i in 1..=14 {
                    assert_eq!(section3(w, z, i), section(w, z, i));
                }
            }
        }
    }
}
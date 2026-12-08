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

// fn section_universal3(w: i64, z: i64, c1: i64, c2: i64) -> i64 {
//     if (z % 26) == w {
//         z / c1
//     } else {
//         (z / c1) * 26 + w + c2
//     }
// }
//
// fn section3(w: i64, z: i64, idx: usize) -> i64 {
//     let (c1, c2, c3): (i64, i64, i64) = match idx {
//         1 => (1,    19,     6),
//         2 => (1,    22,    11),
//         3 => (1,    17,     5),
//         4 => (1,    16,     6),
//         5 => (1,    22,     8),
//         6 => (26,   13,    14),
//         7 => (1,    23,     9),
//         8 => (26,   -12,    4),
//         9 => (26,   -1,     7),
//         10 => (1,   25,    13),
//         11 => (26,  -5,    11),
//         12 => (26,  -2,    11),
//         13 => (26,  0,      6),
//         14 => (26,  -5,     1),
//         _ => panic!()
//     };
//
//     section_universal3(w + c3 - c2, z, c1, c2)
// }

// fn section4_a(w: i64, z: i64, c2: i64) -> i64 {
//     if (z % 26) == w {
//         z
//     } else {
//         z * 26 + w + c2
//     }
// }
// fn section4_b(w: i64, z: i64, c2: i64) -> i64 {
//     if (z % 26) == w {
//         z / 26
//     } else {
//         (z / 26) * 26 + w + c2
//     }
// }
//
// fn section4(w: i64, z: i64, idx: usize) -> i64 {
//     match idx {
//         1 => section4_a(w - 13,  z,   19),
//         2 => section4_a(w - 11,  z,   22),
//         3 => section4_a(w - 12,  z,   17),
//         4 => section4_a(w - 10,  z,   16),
//         5 => section4_a(w - 14,  z,   22),
//         6 => section4_b(w + 1,   z,  13),
//         7 => section4_a(w - 14,  z,   23),
//         8 => section4_b(w + 16,  z,  -12),
//         9 => section4_b(w + 8,   z,  -1),
//         10 => section4_a(w - 12, z,   25),
//         11 => section4_b(w + 16, z,  -5),
//         12 => section4_b(w + 13, z,  -2),
//         13 => section4_b(w + 6,  z,  0),
//         14 => section4_b(w + 6,  z,  -5),
//         _ => panic!()
//     }
// }

fn s_push(w: i64, z: i64) -> i64 {
    z * 26 + w
}
fn s_pop_push(w: i64, z: i64) -> i64 {
    (z / 26) * 26 + w
}

fn section5(w: i64, z: i64, idx: usize) -> i64 {
    let x = match idx {
        1 => -13, 2 => -11, 3 => -12, 4 => -10, 5 => -14, 6 => 1, 7 => -14,
        8 => 16, 9 => 8, 10 => -12, 11 => 16, 12 => 13, 13 => 6, 14 => 6,
        _ => panic!()
    };
    let w = w + x;

    if z % 26 == w {
        match idx {
            1 => z,
            2 => z,
            3 => z,
            4 => z,
            5 => z,
            6 => z / 26, // pop
            7 => z,
            8 => z / 26, // pop
            9 => z / 26,
            10 => z,
            11 => z / 26, // pop
            12 => z / 26, // pop
            13 => z / 26, // pop
            14 => z / 26, // pop
            _ => panic!()
        }
    } else {
        match idx {
            1 => s_push(w + 19, z),
            2 => s_push(w + 22, z),
            3 => s_push(w + 17, z),
            4 => s_push(w + 16, z),
            5 => s_push(w + 22, z),
            6 => s_pop_push(w + 13, z),
            7 => s_push(w + 23, z),
            8 => s_pop_push(w + -12, z),
            9 => s_pop_push(w + -1, z),
            10 => s_push(w + 25, z),
            11 => s_pop_push(w + -5, z),
            12 => s_pop_push(w + -2, z),
            13 => s_pop_push(w + 0, z),
            14 => s_pop_push(w + -5, z),
            _ => panic!()
        }
    }
}

fn program(input: &[i64]) -> i64 {

    let mut z = 0;
    let w = input[0] - 13;
    if z % 26 != w { z = s_push(w + 19, z); }

    let w = input[1] - 11;
    if z % 26 != w { z = s_push(w + 22, z); }

    let w = input[2] - 12;
    if z % 26 != w { z = s_push(w + 17, z); }

    let w = input[3] - 10;
    if z % 26 != w { z = s_push(w + 16, z); }

    let w = input[4] - 14;
    if z % 26 != w { z = s_push(w + 22, z); }

    let w = input[5] + 1;
    if z % 26 != w {
        z = s_pop_push(w + 13, z);
    } else {
        z = z / 26; // pop
    }

    let w = input[6] - 14;
    if z % 26 != w { z = s_push(w + 23, z); }

    let w = input[7] + 16;
    if z % 26 != w {
        z = s_pop_push(w - 12, z);
    } else {
        z = z / 26; // pop
    }

    let w = input[8] + 8;
    if z % 26 != w {
        z = s_pop_push(w - 1, z);
    } else {
        z = z / 26; // pop
    }

    let w = input[9] - 12;
    if z % 26 != w { z = s_push(w + 25, z); }

    let w = input[10] + 16;
    if z % 26 != w {
        z = s_pop_push(w - 5, z);
    } else {
        z = z / 26; // pop
    }

    let w = input[11] + 13;
    if z % 26 != w {
        z = s_pop_push(w - 2, z);
    } else {
        z = z / 26; // pop
    }

    let w = input[12] + 6;
    if z % 26 != w {
        z = s_pop_push(w, z);
    } else {
        z = z / 26; // pop
    }

    let w = input[13] + 6;
    if z % 26 != w {
        z = s_pop_push(w - 5, z);
    } else {
        z = z / 26; // pop
    }

    //print!("{}", z);

    z
}

#[cfg(test)]
mod test {
    use crate::*;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};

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
                    assert_eq!(section5(w, z, i), section(w, z, i));
                }
            }
        }
    }

    #[test]
    fn test5() {
        for seed in 0..10000 {
            let mut rng = StdRng::seed_from_u64(seed);

            let mut input1: Vec<i64> = Vec::new();
            for i in 0..14 { input1.push(rng.random_range(1..=9) as i64); }

            let mut z1 = 0;
            for (i, &w) in input1.iter().enumerate() {
                z1 = section(w, z1, i + 1);
            }

            let mut z2 = 0;
            for (i, &w) in input1.iter().enumerate() {
                z2 = section5(w, z2, i + 1);
            }

            assert_eq!(z1, z2);

            let z3 = program(&input1);

            assert_eq!(z1, z3);
        }
    }
}
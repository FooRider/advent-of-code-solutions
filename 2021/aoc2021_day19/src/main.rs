use std::collections::HashMap;

type Coordinates = (i32, i32, i32);
type ScannerData = (i32, Option<Coordinates>, Vec<Coordinates>);
type Matrix = [[i32; 3]; 3];


fn print_matrix(m: &Matrix) {
    println!("|{:2} {:2} {:2}|", m[0][0], m[0][1], m[0][2]);
    println!("|{:2} {:2} {:2}|", m[1][0], m[1][1], m[1][2]);
    println!("|{:2} {:2} {:2}|", m[2][0], m[2][1], m[2][2]);
}

fn main() {
    let input = include_str!("../input.txt");
    let input = parse_scanner_data(input);
    let (part1, part2) = solve(&input);
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn solve(input: &Vec<ScannerData>) -> (usize, usize) {
    let mut s0 = input[0].clone();

    let mut scanners: Vec<ScannerData> = input.iter().skip(1).map(|s| s.clone()).collect();
    let mut scanner_coords = vec![(0, 0, 0)];

    while scanners.len() > 0 {
        println!("{}", scanners.len());
        let mut found: Vec<(usize, Matrix, Coordinates)> = Vec::new();
        for (i, s1) in scanners.iter().enumerate() {
            if let Some((rotation, coords)) = find_overlap(&s0, s1) {
                found.push((i, rotation, coords));
            }
        }

        found.reverse();
        for (i, rotation, coords) in found {
            scanner_coords.push(coords);
            let (_, _, s1p) = &scanners[i];
            let transformed_points: Vec<Coordinates> = s1p.iter()
                .map(|p| {
                    let (x, y, z) = transform(p, &rotation);
                    (x + coords.0, y + coords.1, z + coords.2)
                })
                .collect();
            for tp in transformed_points {
                if (!s0.2.contains(&tp)) {
                    s0.2.push(tp);
                }
            }
            scanners.remove(i);
        }
    }

    let part1 = s0.2.len();
    let part2 = calculate_furthest_distance(&scanner_coords);

    (part1, part2)
}

fn calculate_furthest_distance(coords: &Vec<Coordinates>) -> usize {
    fn manhattan((x0, y0, z0): &Coordinates, (x1, y1, z1): &Coordinates) -> usize {
        ((x1-x0).abs() + (y1-y0).abs() + (z1-z0).abs()) as usize
    }

    let mut max: usize = 0;
    for p0 in coords.iter() {
        for p1 in coords.iter() {
            let dist = manhattan(p0, p1);
            if (dist > max) {
                max = dist;
            }
        }
    }

    max
}

fn parse_scanner_data(input: &str) -> Vec<ScannerData> {
    input
        .split("\n\n")
        .map(|block| {
            let (header, beacons) = block.split_once("\n").unwrap();
            let scanner_id: i32 = header.trim_matches(['-', 's', 'c', 'a', 'n', 'e', 'r', ' ']).parse().unwrap();
            let beacons: Vec<Coordinates> = beacons.lines()
                .map(|l| {
                    let coords: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect();
                    (coords[0], coords[1], coords[2])
                }).collect();

            (
                scanner_id,
                if scanner_id == 0 { Some((0, 0, 0)) } else { None },
                beacons
            )
        })
        .collect()
}

fn find_overlap(s0: &ScannerData, s1: &ScannerData) -> Option<(Matrix, Coordinates)> {
    for rotation in rotation_matrices() {
        let s1_rotated: ScannerData = (
            s1.0,
            s1.1,
            s1.2.iter().map(|p| transform(p, &rotation)).collect()
        );
        if let Some(translation) = find_overlap_translation_only(s0, &s1_rotated) {
            return Some((rotation, translation));
        }
    }
    None
}

fn find_overlap_translation_only(s0: &ScannerData, s1: &ScannerData) -> Option<Coordinates> {
    let mut differences: HashMap<Coordinates, u32> = HashMap::new();
    for p0 in s0.2.iter() {
        for p1 in s1.2.iter() {
            let delta = (p0.0 - p1.0, p0.1 - p1.1, p0.2 - p1.2);
            let entry = differences.entry(delta).or_insert(0);
            *entry += 1;
            if *entry >= 12 {
                break;
            }
        }
    }

    for (delta, count) in differences {
        if count >= 12 {
            return Some(delta);
        }
    }

    None
}

fn find_overlap_translation_only0(s0: &ScannerData, s1: &ScannerData) -> Option<Coordinates> {
    for p0 in s0.2.iter() {
        for p1 in s1.2.iter() {
            let potential_delta = (p0.0 - p1.0, p0.1 - p1.1, p0.2 - p1.2);
            if does_match(s0, s1, &potential_delta) {
                return Some(potential_delta);
            }
        }
    }
    None
}

fn does_match(s0: &ScannerData, s1: &ScannerData, s1_coordinates: &Coordinates) -> bool {
    let mut matching_beacons = 0;

    for (s0x, s0y, s0z) in &s0.2 {
        let (s1x, s1y, s1z) = (*s0x - s1_coordinates.0, *s0y - s1_coordinates.1, *s0z - s1_coordinates.2);

        if s1.2.contains(&(s1x, s1y, s1z)) {
            matching_beacons += 1;
        }
    }

    matching_beacons >= 12
}

fn determinant(m: &Matrix) -> i32 {
     m[0][0]*m[1][1]*m[2][2] + m[0][1]*m[1][2]*m[2][0] + m[0][2]*m[1][0]*m[2][1]
    -m[2][0]*m[1][1]*m[0][2] - m[2][1]*m[1][2]*m[0][0] - m[2][2]*m[1][0]*m[0][1]
}

fn transform((a, b, c): &Coordinates, [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]]: &Matrix) -> Coordinates {
    (
        m00*a + m01*b + m02*c,
        m10*a + m11*b + m12*c,
        m20*a + m21*b + m22*c
    )
}

fn rotation_matrices() -> impl Iterator<Item = Matrix> {
    let permutations = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0]
    ];
    let signs = [
        [1, 1, 1],
        [1, 1, -1],
        [1, -1, 1],
        [1, -1, -1],
        [-1, 1, 1],
        [-1, 1, -1],
        [-1, -1, 1],
        [-1, -1, -1]
    ];

    let identity: Matrix = [
        [1, 0, 0],
        [0, 1, 0],
        [0, 0, 1]
    ];

    permutations.into_iter()
        .flat_map(move |p| signs.map(|s| (p, s)))
        .map(move |(p, s)| {
            std::array::from_fn(|y|
                std::array::from_fn(|x|
                    identity[y][p[x]] * s[y]))
        })
        .filter(|m| determinant(m) == 1)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use super::*;

    #[test]
    fn overlap1() {
        let input = include_str!("../input-sample.txt");
        let scanner_data = parse_scanner_data(input);

        assert_eq!(scanner_data[0].1, Some((0, 0, 0)));
    }

    #[test]
    fn rotate1() {
        let rotation_matrices: Vec<Matrix> = rotation_matrices().collect();
        assert_eq!(rotation_matrices.len(), 24);
        for m in rotation_matrices {
            print_matrix(&m);
            let det = determinant(&m);
            assert_eq!(det, 1);
            println!("{}", det);
            println!();
        }
    }

    #[test]
    fn rotate2() {
        let rotation_matrices: Vec<Matrix> = rotation_matrices().collect();

        let x0 = (1, 2, 3);

        let all_rotations: HashSet<Coordinates> = rotation_matrices.iter()
            .map(|m| transform(&x0, m)).collect();

        assert_eq!(all_rotations.contains(&(1, 2, 3)), true);
        assert_eq!(all_rotations.contains(&(1, 2, -3)), false);
        assert_eq!(all_rotations.contains(&(1, -2, 3)), false);
        assert_eq!(all_rotations.contains(&(1, -2, -3)), true);
        assert_eq!(all_rotations.contains(&(-1, 2, 3)), false);
        assert_eq!(all_rotations.contains(&(-1, 2, -3)), true);
        assert_eq!(all_rotations.contains(&(-1, -2, 3)), true);
        assert_eq!(all_rotations.contains(&(-1, -2, -3)), false);

        assert_eq!(all_rotations.contains(&(1, 3, 2)), false);
        assert_eq!(all_rotations.contains(&(1, 3, -2)), true);
        assert_eq!(all_rotations.contains(&(1, -3, 2)), true);
        assert_eq!(all_rotations.contains(&(1, -3, -2)), false);
        assert_eq!(all_rotations.contains(&(-1, 3, 2)), true);
        assert_eq!(all_rotations.contains(&(-1, 3, -2)), false);
        assert_eq!(all_rotations.contains(&(-1, -3, 2)), false);
        assert_eq!(all_rotations.contains(&(-1, -3, -2)), true);

        assert_eq!(all_rotations.contains(&(2, 3, 1)), true);
        assert_eq!(all_rotations.contains(&(2, 3, -1)), false);
        assert_eq!(all_rotations.contains(&(2, -3, 1)), false);
        assert_eq!(all_rotations.contains(&(2, -3, -1)), true);
        assert_eq!(all_rotations.contains(&(-2, 3, 1)), false);
        assert_eq!(all_rotations.contains(&(-2, 3, -1)), true);
        assert_eq!(all_rotations.contains(&(-2, -3, 1)), true);
        assert_eq!(all_rotations.contains(&(-2, -3, -1)), false);

        assert_eq!(all_rotations.contains(&(2, 1, 3)), false);
        assert_eq!(all_rotations.contains(&(2, 1, -3)), true);
        assert_eq!(all_rotations.contains(&(2, -1, 3)), true);
        assert_eq!(all_rotations.contains(&(2, -1, -3)), false);
        assert_eq!(all_rotations.contains(&(-2, 1, 3)), true);
        assert_eq!(all_rotations.contains(&(-2, 1, -3)), false);
        assert_eq!(all_rotations.contains(&(-2, -1, 3)), false);
        assert_eq!(all_rotations.contains(&(-2, -1, -3)), true);

        assert_eq!(all_rotations.contains(&(3, 1, 2)), true);
        assert_eq!(all_rotations.contains(&(3, 1, -2)), false);
        assert_eq!(all_rotations.contains(&(3, -1, 2)), false);
        assert_eq!(all_rotations.contains(&(3, -1, -2)), true);
        assert_eq!(all_rotations.contains(&(-3, 1, 2)), false);
        assert_eq!(all_rotations.contains(&(-3, 1, -2)), true);
        assert_eq!(all_rotations.contains(&(-3, -1, 2)), true);
        assert_eq!(all_rotations.contains(&(-3, -1, -2)), false);

        assert_eq!(all_rotations.contains(&(3, 2, 1)), false);
        assert_eq!(all_rotations.contains(&(3, 2, -1)), true);
        assert_eq!(all_rotations.contains(&(3, -2, 1)), true);
        assert_eq!(all_rotations.contains(&(3, -2, -1)), false);
        assert_eq!(all_rotations.contains(&(-3, 2, 1)), true);
        assert_eq!(all_rotations.contains(&(-3, 2, -1)), false);
        assert_eq!(all_rotations.contains(&(-3, -2, 1)), false);
        assert_eq!(all_rotations.contains(&(-3, -2, -1)), true);
    }

    #[test]
    fn find_translation0() {
        let input = include_str!("../input-sample.txt");
        let input = parse_scanner_data(input);
        let s0 = &input[0];
        let s1: ScannerData = (s0.0, s0.1, s0.2.iter().map(|(x, y, z)| (x + 1, y + 1, z + 1)).collect());
        let res = find_overlap_translation_only(s0, &s1);
        println!("{:?}", res);
        assert_eq!(res, Some((-1, -1, -1)))
    }

    #[test]
    fn find_translation1() {
        let input = "--- scanner 0 ---
-618,-824,-621
-537,-823,-458
-447,-329,318
404,-588,-901
544,-627,-890
528,-643,409
-661,-816,-575
390,-675,-793
423,-701,434
-345,-311,381
459,-707,401
-485,-357,347

--- scanner 1 ---
686,422,578
605,423,415
515,917,-361
-336,658,858
-476,619,847
-460,603,-452
729,430,532
-322,571,750
-355,545,-477
413,935,-424
-391,539,-444
553,889,-390";
        let scanner_data = parse_scanner_data(input);

        let s0 = &scanner_data[0];
        let s1 = &scanner_data[1];

        let res = find_overlap_translation_only(s0, s0);
        assert_eq!(res, Some((0, 0, 0)));

        let rotation = [[-1, 0, 0], [0, 1, 0], [0, 0, -1]];
        let s1r: ScannerData = (s1.0, s1.1, s1.2.iter().map(|c| transform(c, &rotation)).collect());

        let res = find_overlap_translation_only(s0, &s1r);
        println!("{:?}", res);
        assert_eq!(res, Some((68, -1246, -43)));
    }

    #[test]
    fn test_find_overlap() {
        let input = include_str!("../input-sample.txt");
        let scanner_data = parse_scanner_data(input);

        let s0 = &scanner_data[0];
        let s1 = &scanner_data[1];

        let res = find_overlap(s0, s1);
        println!("{:?}", res);
    }

    #[test]
    fn test_solve() {
        let input = include_str!("../input-sample.txt");
        let scanner_data = parse_scanner_data(input);

        let (part1, part2) = solve(&scanner_data);
        println!("Part 1: {}", part1);
        println!("Part 2: {}", part2);
        assert_eq!(part1, 79);
        assert_eq!(part2, 3621);
    }
}
type Point = (i32, i32, i32);
type Region = (Point, Point);

fn main() {
    let input = part1_filter(&parse(include_str!("../input.txt")));

    let state: Vec<Region> = Vec::new();
    let state = input.iter().fold(state, |s, i| apply(s, *i));
    let p1 = volume(&state);
    println!("Part 1: {p1}");


    let input = parse(include_str!("../input.txt"));

    let state: Vec<Region> = Vec::new();
    let state = input.iter().fold(state, |s, i| apply(s, *i));
    let p2 = volume(&state);
    println!("Part 2: {p2}");
}

fn apply(state: Vec<Region>, (on_off, instruction_region): (bool, Region)) -> Vec<Region> {
    if on_off {
        let mut state_regions = state.clone();
        let mut instruction_regions = vec![instruction_region];
        let mut i: usize = 0;
        while i < state_regions.len() {
            let mut updated_instruction_regions: Vec<Region> = Vec::new();
            for ir in instruction_regions.iter() {
                let uir = region_minus_region(ir, &state_regions[i]);
                updated_instruction_regions.extend(uir);
            }
            instruction_regions = updated_instruction_regions;
            i += 1;
        }

        state_regions.extend(instruction_regions);
        state_regions
    } else {
        let mut state_regions: Vec<Region> = Vec::new();
        for r in state {
            if !is_region_overlapping(&r, &instruction_region) {
                state_regions.push(r);
            } else {
                let rest = region_minus_region(&r, &instruction_region);
                state_regions.extend(rest);
            }
        }
        state_regions
    }
}

fn parse(input: &str) -> Vec<(bool, Region)> {
    input.lines()
        .map(|l| {
            let (on_off, region) = l.split_once(' ').unwrap();
            let parts: Vec<&str> = region.split(',').collect();
            let [x, y, z] = parts[..] else { panic!(); };

            let on_off = on_off == "on";
            let (min_x, max_x) = x.trim_matches(['x', 'y', 'z', '=']).split_once("..").unwrap();
            let (min_y, max_y) = y.trim_matches(['x', 'y', 'z', '=']).split_once("..").unwrap();
            let (min_z, max_z) = z.trim_matches(['x', 'y', 'z', '=']).split_once("..").unwrap();

            (on_off, ((min_x.parse().unwrap(), min_y.parse().unwrap(), min_z.parse().unwrap()),
                      (max_x.parse().unwrap(), max_y.parse().unwrap(), max_z.parse().unwrap())))
        })
        .collect()
}

fn split_regions(l: &Region, r: &Region) -> (Vec<Region>, Option<Region>, Vec<Region>) {
    if !is_region_overlapping(l, r) {
        return (vec![l.clone()], None as Option<Region>, vec![r.clone()]);
    }

    let common_min_x = l.0.0.max(r.0.0);
    let common_max_x = l.1.0.min(r.1.0);
    let common_min_y = l.0.1.max(r.0.1);
    let common_max_y = l.1.1.min(r.1.1);
    let common_min_z = l.0.2.max(r.0.2);
    let common_max_z = l.1.2.min(r.1.2);

    let common = ((common_min_x, common_min_y, common_min_z), (common_max_x, common_max_y, common_max_z));

    let left_only = region_minus_region(l, r);
    let right_only = region_minus_region(r, l);

    (left_only, Some(common), right_only)
}

fn volume(regions: &Vec<Region>) -> u64 {
    regions.iter()
        .map(|((x0, y0, z0), (x1, y1, z1))|
            ((x1 + 1 - x0) as u64) * ((y1 + 1 - y0) as u64) * ((z1 + 1 - z0) as u64)
        )
        .sum()
}

fn region_minus_region(l: &Region, r: &Region) -> Vec<Region> {
    if !is_region_overlapping(l, r) {
        return vec![*l];
    }

    let ((l_min_x, l_min_y, l_min_z), (l_max_x, l_max_y, l_max_z)) = *l;

    let (r_min_x, r_max_x) = (r.0.0.max(l_min_x), r.1.0.min(l_max_x));
    let (r_min_y, r_max_y) = (r.0.1.max(l_min_y), r.1.1.min(l_max_y));
    let (r_min_z, r_max_z) = (r.0.2.max(l_min_z), r.1.2.min(l_max_z));

    vec![
        ((l_min_x, l_min_y, l_min_z), (r_min_x - 1, r_min_y - 1, r_min_z - 1)),
        ((r_min_x, l_min_y, l_min_z), (r_max_x, r_min_y - 1, r_min_z - 1)),
        ((r_max_x + 1, l_min_y, l_min_z), (l_max_x, r_min_y - 1, r_min_z - 1)),

        ((l_min_x, r_min_y, l_min_z), (r_min_x - 1, r_max_y, r_min_z - 1)),
        ((r_min_x, r_min_y, l_min_z), (r_max_x, r_max_y, r_min_z - 1)),
        ((r_max_x + 1, r_min_y, l_min_z), (l_max_x, r_max_y, r_min_z - 1)),

        ((l_min_x, r_max_y + 1, l_min_z), (r_min_x - 1, l_max_y, r_min_z - 1)),
        ((r_min_x, r_max_y + 1, l_min_z), (r_max_x, l_max_y, r_min_z - 1)),
        ((r_max_x + 1, r_max_y + 1, l_min_z), (l_max_x, l_max_y, r_min_z - 1)),


        ((l_min_x, l_min_y, r_min_z), (r_min_x - 1, r_min_y - 1, r_max_z)),
        ((r_min_x, l_min_y, r_min_z), (r_max_x, r_min_y - 1, r_max_z)),
        ((r_max_x + 1, l_min_y, r_min_z), (l_max_x, r_min_y - 1, r_max_z)),

        ((l_min_x, r_min_y, r_min_z), (r_min_x - 1, r_max_y, r_max_z)),
        //((r_min_x, r_min_y, r_min_z), (r_max_x, r_max_y, r_max_z)),           // r only
        ((r_max_x + 1, r_min_y, r_min_z), (l_max_x, r_max_y, r_max_z)),

        ((l_min_x, r_max_y + 1, r_min_z), (r_min_x - 1, l_max_y, r_max_z)),
        ((r_min_x, r_max_y + 1, r_min_z), (r_max_x, l_max_y, r_max_z)),
        ((r_max_x + 1, r_max_y + 1, r_min_z), (l_max_x, l_max_y, r_max_z)),


        ((l_min_x, l_min_y, r_max_z + 1), (r_min_x - 1, r_min_y - 1, l_max_z)),
        ((r_min_x, l_min_y, r_max_z + 1), (r_max_x, r_min_y - 1, l_max_z)),
        ((r_max_x + 1, l_min_y, r_max_z + 1), (l_max_x, r_min_y - 1, l_max_z)),

        ((l_min_x, r_min_y, r_max_z + 1), (r_min_x - 1, r_max_y, l_max_z)),
        ((r_min_x, r_min_y, r_max_z + 1), (r_max_x, r_max_y, l_max_z)),
        ((r_max_x + 1, r_min_y, r_max_z + 1), (l_max_x, r_max_y, l_max_z)),

        ((l_min_x, r_max_y + 1, r_max_z + 1), (r_min_x - 1, l_max_y, l_max_z)),
        ((r_min_x, r_max_y + 1, r_max_z + 1), (r_max_x, l_max_y, l_max_z)),
        ((r_max_x + 1, r_max_y + 1, r_max_z + 1), (l_max_x, l_max_y, l_max_z)),
    ]
        .iter()
        .filter(|(min, max)| min.0 <= max.0 && min.1 <= max.1 && min.2 <= max.2)
        .map(|r| *r)
        .collect()
}

fn part1_filter(input: &Vec<(bool, Region)>) -> Vec<(bool, Region)> {
    input.iter()
        .filter(|(_, r)| is_region_overlapping(r, &((-50, -50, -50), (50, 50, 50))))
        .map(|x| *x)
        .collect()
}

#[inline(always)]
fn is_region_overlapping(l: &Region, r: &Region) -> bool {
    let common_min_x = l.0.0.max(r.0.0);
    let common_max_x = l.1.0.min(r.1.0);
    let common_min_y = l.0.1.max(r.0.1);
    let common_max_y = l.1.1.min(r.1.1);
    let common_min_z = l.0.2.max(r.0.2);
    let common_max_z = l.1.2.min(r.1.2);

    (common_min_x <= common_max_x) && (common_min_y <= common_max_y) && (common_min_z <= common_max_z)
}

#[inline(always)]
fn is_point_inside((x, y, z): &Point, ((min_x, min_y, min_z), (max_x, max_y, max_z)): &Region) -> bool {
    min_x <= x && x <= max_x && min_y <= y && y <= max_y && min_z <= z && z <= max_z
}

#[cfg(test)]
mod test {
    use crate::{is_region_overlapping, region_minus_region, parse, Region, apply, volume, part1_filter};

    #[test]
    fn test_region_overlapping() {
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((0, 0, 0), (0, 0, 0))), true);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((5, 5, 5), (7, 7, 7))), true);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((-10, -10, -10), (0, 0, 0))), true);
        assert_eq!(is_region_overlapping(&((-10, -10, -10), (10, 10, 10)), &((0, 0, -20), (0, 0, 20))), true);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((-2, -2, -2), (0, 0, 0))), true);

        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((-2, -2, -2), (-1, 0, 0))), false);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((-2, -2, -2), (0, -1, 0))), false);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((-2, -2, -2), (0, 0, -1))), false);

        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((11, 5, 5), (11, 5, 5))), false);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((5, 11, 5), (5, 11, 5))), false);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((5, 5, 11), (5, 5, 11))), false);

        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((-1, 5, 5), (-1, 5, 5))), false);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((5, -1, 5), (5, -1, 5))), false);
        assert_eq!(is_region_overlapping(&((0, 0, 0), (10, 10, 10)), &((5, 5, -1), (5, 5, -1))), false);
    }

    #[test]
    fn test_rmr_1() {
        let l = ((0, 0, 0), (10, 10, 10));
        let r = ((0, 0, 0), (0, 0, 0));

        let outer = region_minus_region(&r, &l);
        assert_eq!(outer.len(), 0);

        let outer = region_minus_region(&l, &r);
        assert_eq!(outer.len(), 7);

        assert!(!outer.contains(&((0, 0, 0), (0, 0, 0))));
        assert!(outer.contains(&((0, 0, 1), (0, 0, 10))));
        assert!(outer.contains(&((0, 1, 0), (0, 10, 0))));
        assert!(outer.contains(&((0, 1, 1), (0, 10, 10))));

        assert!(outer.contains(&((1, 0, 0), (10, 0, 0))));
        assert!(outer.contains(&((1, 0, 1), (10, 0, 10))));
        assert!(outer.contains(&((1, 1, 0), (10, 10, 0))));
        assert!(outer.contains(&((1, 1, 1), (10, 10, 10))));
    }

    #[test]
    fn test_rmr_2() {
        let l = ((-10, -10, -10), (10, 10, 10));
        let r = ((0, 0, 0), (0, 0, 0));

        let outer = region_minus_region(&r, &l);
        assert_eq!(outer.len(), 0);

        let outer = region_minus_region(&l, &r);
        assert_eq!(outer.len(), 26);

        assert!(outer.contains(&((-10, -10, -10), (-1, -1, -1))));
        assert!(outer.contains(&((0, -10, -10), (0, -1, -1))));
        assert!(outer.contains(&((1, -10, -10), (10, -1, -1))));

        assert!(outer.contains(&((-10, 0, -10), (-1, 0, -1))));
        assert!(outer.contains(&((0, 0, -10), (0, 0, -1))));
        assert!(outer.contains(&((1, 0, -10), (10, 0, -1))));

        assert!(outer.contains(&((-10, 1, -10), (-1, 10, -1))));
        assert!(outer.contains(&((0, 1, -10), (0, 10, -1))));
        assert!(outer.contains(&((1, 1, -10), (10, 10, -1))));


        assert!(outer.contains(&((-10, -10, 0), (-1, -1, 0))));
        assert!(outer.contains(&((0, -10, 0), (0, -1, 0))));
        assert!(outer.contains(&((1, -10, 0), (10, -1, 0))));

        assert!(outer.contains(&((-10, 0, 0), (-1, 0, 0))));
        assert!(!outer.contains(&((0, 0, 0), (0, 0, 0))));     // does not contain
        assert!(outer.contains(&((1, 0, 0), (10, 0, 0))));

        assert!(outer.contains(&((-10, 1, 0), (-1, 10, 0))));
        assert!(outer.contains(&((0, 1, 0), (0, 10, 0))));
        assert!(outer.contains(&((1, 1, 0), (10, 10, 0))));


        assert!(outer.contains(&((-10, -10, 1), (-1, -1, 10))));
        assert!(outer.contains(&((0, -10, 1), (0, -1, 10))));
        assert!(outer.contains(&((1, -10, 1), (10, -1, 10))));

        assert!(outer.contains(&((-10, 0, 1), (-1, 0, 10))));
        assert!(outer.contains(&((0, 0, 1), (0, 0, 10))));
        assert!(outer.contains(&((1, 0, 1), (10, 0, 10))));

        assert!(outer.contains(&((-10, 1, 1), (-1, 10, 10))));
        assert!(outer.contains(&((0, 1, 1), (0, 10, 10))));
        assert!(outer.contains(&((1, 1, 1), (10, 10, 10))));
    }

    #[test]
    fn test_apply() {
        let state: Vec<Region> = Vec::new();

        let state = apply(state, (true, ((0, 0, 0), (0, 0, 0))));
        assert_eq!(state.len(), 1);
        assert_eq!(*state.first().unwrap(), ((0, 0, 0), (0, 0, 0)));

        let state = apply(state, (true, ((0, 0, 0), (0, 0, 0))));
        assert_eq!(state.len(), 1);
        assert_eq!(*state.first().unwrap(), ((0, 0, 0), (0, 0, 0)));

        let state = apply(state, (true, ((0, 0, 0), (10, 10, 10))));
        assert!(state.contains(&((0, 0, 0), (0, 0, 0))));
        assert!(state.contains(&((0, 0, 1), (0, 0, 10))));
        assert!(state.contains(&((0, 1, 0), (0, 10, 0))));
        assert!(state.contains(&((0, 1, 1), (0, 10, 10))));
        assert!(state.contains(&((1, 0, 0), (10, 0, 0))));
        assert!(state.contains(&((1, 0, 1), (10, 0, 10))));
        assert!(state.contains(&((1, 1, 0), (10, 10, 0))));
        assert!(state.contains(&((1, 1, 1), (10, 10, 10))));
        assert_eq!(volume(&state), 11*11*11);

        let state = apply(state, (true, ((20, 20, 20), (21, 21, 21))));
        assert_eq!(volume(&state), 11*11*11 + 2*2*2);

        let state = apply(state, (true, ((10, 10, 10), (20, 20, 20))));
        assert_eq!(volume(&state), 11*11*11 + 2*2*2 - 2 + 11*11*11);
    }

    #[test]
    fn test_part1_1() {
        let input = part1_filter(&parse(include_str!("../input-sample.txt")));

        let state: Vec<Region> = Vec::new();
        let state = input.iter().fold(state, |s, i| apply(s, *i));
        let p1 = volume(&state);
        assert_eq!(p1, 39);
    }

    #[test]
    fn test_part1_2() {
        let input = part1_filter(&parse(include_str!("../input-sample2.txt")));

        let state: Vec<Region> = Vec::new();
        let state = input.iter().fold(state, |s, i| apply(s, *i));
        let p1 = volume(&state);
        assert_eq!(p1, 590784);
    }

    #[test]
    fn test_part2_1() {
        let input = parse(include_str!("../input-sample3.txt"));

        let state: Vec<Region> = Vec::new();
        let state = input.iter().fold(state, |s, i| apply(s, *i));
        let p2 = volume(&state);
        assert_eq!(p2, 2758514936282235);
    }
}
fn main() {
    let p1 = part1(parse(include_str!("../input.txt")));
    println!("Part 1: {p1}");
    let p2 = part2(parse(include_str!("../input.txt")));
    println!("Part 2: {p2}");
}

fn part1(program: Vec<u8>) -> usize {
    let mut res: usize = 0;
    for i in program {
        let mut steps = ((i as usize + 6) - (res % 6)) % 6;
        if steps == 0 { steps = 6; }
        res += steps;
    }
    res
}

fn part2(mut program: Vec<u8>) -> usize {
    let mut counts = [0usize; 6];
    for i in program {
        counts[i as usize] += 1;
    }

    let mut position = 0usize;
    let instruction = 0; // r
    if counts[instruction] > 0 { position += counts[instruction] * 6; }
    let instruction = 5; // v
    if counts[instruction] > 0 { position += ((instruction + 6) - (position % 6)) % 6 + (counts[instruction] - 1) * 6; }
    let instruction = 4; // b
    if counts[instruction] > 0 { position += ((instruction + 6) - (position % 6)) % 6 + (counts[instruction] - 1) * 6; }
    let instruction = 3; // g
    if counts[instruction] > 0 { position += ((instruction + 6) - (position % 6)) % 6 + (counts[instruction] - 1) * 6; }
    let instruction = 2; // v
    if counts[instruction] > 0 { position += ((instruction + 6) - (position % 6)) % 6 + (counts[instruction] - 1) * 6; }
    let instruction = 1; // o
    if counts[instruction] > 0 { position += ((instruction + 6) - (position % 6)) % 6 + (counts[instruction] - 1) * 6; }

    position
}

fn parse(input: &str) -> Vec<u8> {
    input.chars()
        .map(|ch|
            match ch {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!()
            })
        .collect()
}

#[cfg(test)]
mod test {
    use crate::{parse, part1, part2};

    #[test]
    fn test_part1() {
        assert_eq!(part1(parse("obbvb")), 16);
        assert_eq!(part1(parse("roygbv")), 11);
        assert_eq!(part1(parse("vbgyor")), 30);
        assert_eq!(part1(parse("vvvvvv")), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(parse("rybryb")), 32);
        assert_eq!(part2(parse("vrvbvg")), 33);
        assert_eq!(part2(parse("groovyyoyo")), 55);
        assert_eq!(part2(parse("roygbvroygbvroygbv")), 103);
    }
}
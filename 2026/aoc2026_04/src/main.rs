type Pattern = Vec<Option<u8>>;

fn parse(input: &str) -> Vec<Pattern> {
    input
        .lines()
        .map(parse_line)
        .collect()
}

fn parse_line(input: &str) -> Pattern {
    input.chars()
        .map(|ch|
            match ch {
                'r' => Some(0),
                'o' => Some(1),
                'y' => Some(2),
                'g' => Some(3),
                'b' => Some(4),
                'v' => Some(5),
                '?' => None,
                _ => panic!("Invalid input")
            }
        )
        .collect()
}

fn min_instruction_length(pattern: &Pattern) -> usize {
    for i in 1..=pattern.len() {
        if try_instruction_length(pattern, i) {
            return i
        }
    }

    panic!("Solution should have been found by now")
}

fn try_instruction_length(pattern: &Pattern, length: usize) -> bool {
    let mut instructions = vec![0u8; length];
    for (i, &color) in pattern.iter().enumerate() {
        if let Some(color) = color {
            let idx = i % length;
            let color_mask = color_to_mask(&color);
            if instructions[idx] | color_mask != color_mask { return false; }
            instructions[idx] = color_mask;
        }
    }
    return true;

    fn color_to_mask(color: &u8) -> u8 {
        1u8 << color
    }
}

fn part1(input: &Vec<Pattern>) -> usize {
    input.iter().map(min_instruction_length).sum()
}

fn part2(input: &Vec<Pattern>) -> usize {
    let pattern = input.concat();
    min_instruction_length(&pattern)
}

fn main() {
    let input = parse(include_str!("../input.txt"));
    let p1 = part1(&input);
    println!("Part 1: {p1}");

    let p2 = part2(&input);
    println!("Part 2: {p2}");
}

#[cfg(test)]
mod test {
    use crate::{min_instruction_length, try_instruction_length, parse_line, parse, part1, part2};

    const INPUT1: &str = "rgbrgbrgbr";
    const INPUT2: &str = "?rv";
    const INPUT3: &str = "o??v???y";
    const INPUT4: &str = "??bg?v??";
    const INPUT5: &str = "??b?????";
    const INPUT6: &str = "???";

    const INPUT7: &str = "r???oooy";

    const INPUT_P2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_try_instruction_length() {
        assert!(!try_instruction_length(&parse_line(INPUT1), 1));
        assert!(!try_instruction_length(&parse_line(INPUT1), 2));
        assert!(try_instruction_length(&parse_line(INPUT1), 3));

        assert!(!try_instruction_length(&parse_line(INPUT2), 1));
        assert!(try_instruction_length(&parse_line(INPUT2), 2));
    }

    #[test]
    fn test_min_instruction_length2() {
        assert_eq!(min_instruction_length(&parse_line(INPUT1)), 3);
        assert_eq!(min_instruction_length(&parse_line(INPUT2)), 2);
        assert_eq!(min_instruction_length(&parse_line(INPUT3)), 5);
        assert_eq!(min_instruction_length(&parse_line(INPUT4)), 4);
        assert_eq!(min_instruction_length(&parse_line(INPUT5)), 1);
        assert_eq!(min_instruction_length(&parse_line(INPUT6)), 1);
        assert_eq!(min_instruction_length(&parse_line(INPUT7)), 8);
    }

    #[test]
    fn test_part1() {
        let input = parse("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???");
        let p1 = part1(&input);
        assert_eq!(p1, 16);
    }

    #[test]
    fn test_part2() {
        let input = parse(INPUT_P2);
        let p2 = part2(&input);
        assert_eq!(p2, 16)
    }
}
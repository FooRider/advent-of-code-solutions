fn main() {
    let (seed, start, length) = parse(include_str!("../input.txt"));
    let p1 = part1(seed, start, length);
    println!("Part 1: {}", p1);
    let p2 = part1(seed, start + 100000000000000, length);
    println!("Part 2: {}", p2);
}

fn parse(input: &str) -> (&str, usize, usize) {
    let lines: Vec<&str> = input.lines().collect();
    let [l1, l2, l3] = lines[..] else { panic!() };

    let seed = &l1[6..];
    let Ok(start) = (&l2[16..]).parse() else { panic!(); };
    let Ok(length) = (&l3[17..]).parse() else { panic!(); };
    (seed, start, length)
}

fn part1(seed: &str, start: usize, length: usize) -> String {
    let start_idx = start - 1;
    let seed_chars: Vec<char> = seed.chars().collect();
    let seed_length = seed_chars.len();

    let mut result = String::new();
    for pos in start_idx..(start_idx+length) {
        result.push(seed_chars[get_letter_index(seed_length, pos)])
    }
    result
}

// 0
// 1 2
// 2 3 4
// 3 4 5 6
// 4 5 6 7 8
// 5 6 7 8 9 10
// r r+1 r+2 ... 2*r-1

fn get_letter_index(seed_length: usize, position: usize) -> usize {
    if position < seed_length {
        position
    } else {
        let mut row = 0usize;
        let mut extended = seed_length;
        while position >= extended {
            row += 1;
            extended += row;
        }
        let column = position - seed_length - (row - 1) * row / 2;

        //println!("{position} -> row: {row}\t column: {column}");
        let prev_pos = (row-1) + (row - column - 1);

        get_letter_index(seed_length, prev_pos)
    }
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn test_gli() {
        // for pos in 0..15 {
        //     println!("{}\t{}", pos, get_letter_index(5, pos));
        // }
        assert_eq!(get_letter_index(5, 0), 0);
        assert_eq!(get_letter_index(5, 1), 1);
        assert_eq!(get_letter_index(5, 2), 2);
        assert_eq!(get_letter_index(5, 3), 3);
        assert_eq!(get_letter_index(5, 4), 4);
        assert_eq!(get_letter_index(5, 5), 0);
        assert_eq!(get_letter_index(5, 6), 2);
        assert_eq!(get_letter_index(5, 7), 1);
        assert_eq!(get_letter_index(5, 8), 4);
        assert_eq!(get_letter_index(5, 9), 3);
        assert_eq!(get_letter_index(5, 10), 2);
        assert_eq!(get_letter_index(5, 11), 2);
        assert_eq!(get_letter_index(5, 12), 0);
        assert_eq!(get_letter_index(5, 13), 4);
        assert_eq!(get_letter_index(5, 14), 3);

    }

    #[test]
    fn test_part1() {
        let res = part1("abcde", 60, 8);
        assert_eq!("dceacbed", res);
    }
}
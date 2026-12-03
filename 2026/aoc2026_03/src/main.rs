use std::collections::HashSet;

type Point = (usize, usize);

fn main() {
    let p1 = part1(parse(include_str!("../input.txt")));
    println!("Part 1: {p1}");

    let p2 = part2(parse(include_str!("../input.txt")));
    println!("Part 2: {p2}");
}

fn part1(input: HashSet<Point>) -> usize {
    let mut width: usize = 0;
    let mut height: usize = 0;

    for (x1, y1) in &input {
        if x1 + 1 > width { width = x1 + 1; }
        if y1 + 1 > height { height = y1 + 1; }
    }

    let mut found_squares = 0usize;
    for &(x1, y1) in &input {
        for x2 in (x1+1)..width {
            if !input.contains(&(x2, y1)) { continue; }
            let size = x2 - x1;
            if y1 + size >= height { continue; }
            if !input.contains(&(x1, y1 + size)) { continue; }
            if !input.contains(&(x1 + size, y1 + size)) { continue; }
            found_squares += 1;
        }
    }

    found_squares
}

fn part2(input: HashSet<Point>) -> usize {
    let mut width: usize = 0;
    let mut height: usize = 0;

    for (x1, y1) in &input {
        if x1 + 1 > width { width = x1 + 1; }
        if y1 + 1 > height { height = y1 + 1; }
    }

    let mut found_squares = 0usize;
    for &(x1, y1) in &input {
        for x2 in (x1+1)..width {
           for y2 in y1..height {
               if !input.contains(&(x2, y2)) { continue; }
               let dx = x2 - x1;
               let dy = y2 - y1;

               let (x3, y3) = (x1 as i32 - dy as i32, y1 as i32 + dx as i32);
               let (x4, y4) = (x3 as i32 + dx as i32, y3 as i32 + dy as i32);

               if x3 < 0 || x3 >= width as i32 || x4 < 0 || x4 >= width as i32 { continue; }
               if y3 < 0 || y3 >= height as i32 || y4 < 0 || y4 >= height as i32 { continue; }

               if !input.contains(&(x3 as usize, y3 as usize)) { continue; }
               if !input.contains(&(x4 as usize, y4 as usize)) { continue; }
               found_squares += 1;
           }
        }
    }

    found_squares
}

fn parse(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, l)| {
            l.chars().enumerate().filter_map(move |(x, ch)|
                if ch == '#' { Some((x, y)) } else { None }
            )
        })
        .collect()
}

#[cfg(test)]
mod test {
    use crate::{parse, part1, part2};

    #[test]
    fn test_part1_1() {
        let inputs = vec![
"#...#
.....
.....
.....
#...#",

".#..#
.....
.....
.#..#
.....",

".....
.....
.##..
.##..
.....",

"#.###
.##.#
##.##
.#.#.
.##.#"];

        for i in inputs {
            assert_eq!(part1(parse(i)), 1);
        }
    }

    #[test]
    fn test_part1_2() {
        let inputs = vec![
"#..#
.##.
.##.
#..#",

"#...#
.....
..#.#
.....
#.#.#",

"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",

".##..
.##.#
.....
#.##.
..##."];
        for i in inputs {
            assert_eq!(part1(parse(i)), 2);
        }
    }

    #[test]
    fn test_part1_5() {
        let inputs = vec![
"#.#.#
.....
#.#.#
.....
#.#.#"];
        for i in inputs {
            assert_eq!(part1(parse(i)), 5);
        }
    }

    #[test]
    fn test_part1_30() {
        let inputs = vec![
"#####
#####
#####
#####
#####"];
        for i in inputs {
            assert_eq!(part1(parse(i)), 30);
        }
    }

    #[test]
    fn test_part2_1() {
        let inputs = vec![
"#...#
.....
.....
.....
#...#",

".#...
....#
.....
#....
...#.",

"..#..
.....
#...#
.....
..#..",

"....#..
.......
#......
.......
......#
.......
..#...."];

        for i in inputs {
            assert_eq!(part2(parse(i)), 1);
        }
    }

    #[test]
    fn test_part2_6() {
        let inputs = vec![
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",

"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."];

        for i in inputs {
            assert_eq!(part2(parse(i)), 6);
        }
    }

    #[test]
    fn test_part2_5() {
        let inputs = vec![
"#.###
.##.#
##.##
.#.#.
.##.#"];

        for i in inputs {
            assert_eq!(part2(parse(i)), 5);
        }
    }

    #[test]
    fn test_part2_196() {
        let inputs = vec![
"#######
#######
#######
#######
#######
#######
#######"];

        for i in inputs {
            assert_eq!(part2(parse(i)), 196);
        }
    }
}
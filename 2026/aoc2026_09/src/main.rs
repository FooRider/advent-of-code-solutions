use std::fmt::{Display, Formatter, Write};

fn main() {
    let input = parse(include_str!("../input.txt"));
    let p1 = part1(&input);
    println!("Part 1: {p1}");
}

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
enum Trace {
    Damaged,
    Obstruction,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft
}

#[derive(PartialEq, Eq, Copy, Clone)]
enum Direction {
    Up,
    Right,
    Down,
    Left
}

#[derive(PartialEq, Clone, Debug)]
struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>
}

impl Trace {
    fn parse(ch: char) -> Option<Trace> {
        match ch {
            '#' => Some(Trace::Obstruction),
            '.' => Some(Trace::Damaged),
            '|' => Some(Trace::Vertical),
            '-' => Some(Trace::Horizontal),
            'F' => Some(Trace::BelowRight),
            '7' => Some(Trace::BelowLeft),
            'L' => Some(Trace::AboveRight),
            'J' => Some(Trace::AboveLeft),
            _ => None
        }
    }

    fn to_char(&self) -> char {
        match self {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::BelowRight => 'F',
            Trace::BelowLeft => '7',
            Trace::AboveRight => 'L',
            Trace::AboveLeft => 'J'
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_char(self.to_char())
    }
}

impl<T> Grid<T> {
    fn get(&self, x: usize, y: usize) -> &T { &self.cells[y * self.width + x] }
    fn set(&mut self, x: usize, y: usize, value: T) { self.cells[y * self.width + x] = value; }
}

impl<T: Copy> Grid<T> {
    fn build(width: usize, height: usize, data: &[T]) -> Grid<T> {
        let cells: Vec<T> = data.iter().map(|i| *i).collect();
        Grid {
            width,
            height,
            cells
        }
    }
}

impl<T : Display> Grid<T> {
    fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!("{}", self.get(x, y));
            }
            println!()
        }
    }
}

fn parse(input: &str) -> Grid<Trace> {
    let lines: Vec<&str> = input.lines().collect();
    let width = lines[0].len();
    let height = lines.len();
    let cells: Vec<Trace> = input.chars().filter_map(Trace::parse).collect();

    Grid::build(width, height, &cells)
}

fn determine_step(base: &Grid<Trace>) -> Vec<((usize, usize), Trace)> {
    let mut res = Vec::new();

    for y in 0..base.height {
        for x in 0..base.width {
            if *base.get(x, y) != Trace::Damaged { continue }

            let mut necessary_directions = Vec::new();
            let mut possible_directions = Vec::new();

            if x > 0 {
                match *base.get(x - 1, y) {
                    Trace::Damaged => { possible_directions.push(Direction::Left); }
                    Trace::Horizontal => { necessary_directions.push(Direction::Left); }
                    Trace::BelowRight => { necessary_directions.push(Direction::Left); }
                    Trace::AboveRight => { necessary_directions.push(Direction::Left); }
                    Trace::Obstruction => { }
                    Trace::Vertical => { }
                    Trace::BelowLeft => { }
                    Trace::AboveLeft => { }
                }
            }
            if x < base.width - 1 {
                match *base.get(x + 1, y) {
                    Trace::Damaged => { possible_directions.push(Direction::Right); }
                    Trace::Horizontal => { necessary_directions.push(Direction::Right); }
                    Trace::BelowLeft => { necessary_directions.push(Direction::Right); }
                    Trace::AboveLeft => { necessary_directions.push(Direction::Right); }
                    Trace::Obstruction => { }
                    Trace::Vertical => { }
                    Trace::BelowRight => { }
                    Trace::AboveRight => { }
                }
            }

            if y > 0 {
                match *base.get(x, y - 1) {
                    Trace::Damaged => { possible_directions.push(Direction::Up); }
                    Trace::Vertical => { necessary_directions.push(Direction::Up); }
                    Trace::BelowRight => { necessary_directions.push(Direction::Up); }
                    Trace::BelowLeft => { necessary_directions.push(Direction::Up); }
                    Trace::Obstruction => { }
                    Trace::Horizontal => { }
                    Trace::AboveRight => { }
                    Trace::AboveLeft => { }
                }
            }
            if y < base.width - 1 {
                match *base.get(x, y + 1) {
                    Trace::Damaged => { possible_directions.push(Direction::Down); }
                    Trace::Vertical => { necessary_directions.push(Direction::Down); }
                    Trace::AboveLeft => { necessary_directions.push(Direction::Down); }
                    Trace::AboveRight => { necessary_directions.push(Direction::Down); }
                    Trace::Obstruction => { }
                    Trace::Horizontal => { }
                    Trace::BelowRight => { }
                    Trace::BelowLeft => { }
                }
            }

            // if neighboring_connected_traces + neighboring_damaged_traces == 2 {
            //     println!("({x}, {y}) is fully determined");
            // } else if neighboring_connected_traces == 2 {
            //     println!("({x}, {y}) is fully determined");
            // }

            let mut directions = None;
            if necessary_directions.len() == 2 {
                directions = Some(necessary_directions);
            } else if necessary_directions.len() + possible_directions.len() == 2 {
                directions = Some(necessary_directions.into_iter().chain(possible_directions).collect());
            }

            if let Some(directions) = directions {
                if directions.contains(&Direction::Up) {
                    if directions.contains(&Direction::Down) {
                        res.push(((x, y), Trace::Vertical));
                    } else if directions.contains(&Direction::Left) {
                        res.push(((x, y), Trace::AboveLeft));
                    } else if directions.contains(&Direction::Right) {
                        res.push(((x, y), Trace::AboveRight));
                    } else { panic!() }
                } else if directions.contains(&Direction::Left) {
                    if directions.contains(&Direction::Down) {
                        res.push(((x, y), Trace::BelowLeft));
                    } else if directions.contains(&Direction::Right) {
                        res.push(((x, y), Trace::Horizontal));
                    } else { panic!() }
                } else if directions.contains(&Direction::Down) {
                    if directions.contains(&Direction::Right) {
                        res.push(((x, y), Trace::BelowRight));
                    } else { panic!() }
                } else { panic!() }
            }
        }
    }

    res
}

fn part1(input: &Grid<Trace>) -> usize {
    let mut g = input.clone();

    let mut determinations = determine_step(&g);
    while determinations.len() > 0 {
        for ((x, y), trace) in determinations {
            g.set(x, y, trace);
        }
        determinations = determine_step(&g);
    }

    let mut total_price = 0;
    for y in 0..g.height {
        for x in 0..g.width {
            //if g.get(x, y) != input.get(x, y) {
            let t = g.get(x, y);
            if t != &Trace::Damaged && t != &Trace::Obstruction {
                total_price += price(*g.get(x, y)) * (1 + y + x * 1000);
            }
        }
    }

    total_price
}

fn price(t: Trace) -> usize {
    match t {
        Trace::Damaged => panic!(),
        Trace::Obstruction => panic!(),
        Trace::Vertical => 2,
        Trace::Horizontal => 3,
        Trace::BelowRight => 5,
        Trace::BelowLeft => 7,
        Trace::AboveRight => 11,
        Trace::AboveLeft => 13
    }
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn test_part1() {
        assert_eq!(290521, part1(&parse(INPUT0)));
    }

    #[test]
    fn test1() {
        let mut g = parse(INPUT0);
        g.print(); println!();

        let mut determinations = determine_step(&g);
        while determinations.len() > 0 {
            for ((x, y), trace) in determinations {
                g.set(x, y, trace);
            }
            determinations = determine_step(&g);
        }

        g.print(); println!();

        assert_eq!(parse(INPUT0_SOLUTION), g);
    }

    const INPUT0: &str =
"...#..
 ......
 F...F.
 L..7..
 ......
 ...#..";

    const INPUT0_SOLUTION: &str =
"F-7#F7
 L.....
 F..JF.
 L..7..
 F.....
 L-J#LJ";
}
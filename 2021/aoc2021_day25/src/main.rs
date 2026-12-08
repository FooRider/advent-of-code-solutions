#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    East,
    South,
    Empty
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Place>
}

fn main() {
    let g = Grid::parse(include_str!("../input.txt"));
    let p1 = part1(&g);
    println!("Part 1: {p1}");
}

fn part1(grid: &Grid) -> usize {
    let mut num_steps = 0;
    let mut next = grid.clone();
    let mut previous = Grid::parse(".");
    while previous != next {
        num_steps += 1;
        previous = next;
        next = previous.step();
    }
    num_steps
}

impl Grid {
    fn get(&self, x: usize, y: usize) -> Place {
        self.cells[y * self.width + x]
    }

    fn parse(input: &str) -> Self {
        let input: Vec<&str> = input.lines().collect();

        let height = input.len();
        let width = input.first().unwrap().len();
        let cells:Vec<Place> = input.iter().flat_map(
            |&l| l.chars().map(|ch| match ch {
                '>' => Place::East,
                'v' => Place::South,
                '.' => Place::Empty,
                _ => panic!("Invalid input")
            })
        ).collect();

        Grid {
            width,
            height,
            cells
        }
    }

    fn step(&self) -> Grid {
        self.step_east().step_south()
    }

    fn step_east(&self) -> Grid {
        let mut can_move_mask = vec![false; self.width * self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == Place::East {
                    let (nx, ny) = ((x + 1)%self.width, y);
                    if self.get(nx, ny) == Place::Empty {
                        can_move_mask[y * self.width + x] = true;
                    }
                }
            }
        }

        let mut result = vec![Place::Empty; self.width * self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == Place::South {
                    result[y * self.width + x] = Place::South;
                } else if self.get(x, y) == Place::East {
                    if can_move_mask[y * self.width + x] {
                        let (nx, ny) = ((x + 1) % self.width, y);
                        result[ny * self.width + nx] = Place::East;
                    } else {
                        result[y * self.width + x] = Place::East;
                    }
                }
            }
        }

        Grid {
            width: self.width,
            height: self.height,
            cells: result
        }
    }

    fn step_south(&self) -> Grid {
        let mut can_move_mask = vec![false; self.width * self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == Place::South {
                    let (nx, ny) = (x, (y + 1)%self.height);
                    if self.get(nx, ny) == Place::Empty {
                        can_move_mask[y * self.width + x] = true;
                    }
                }
            }
        }

        let mut result = vec![Place::Empty; self.width * self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == Place::East {
                    result[y * self.width + x] = Place::East;
                } else if self.get(x, y) == Place::South {
                    if can_move_mask[y * self.width + x] {
                        let (nx, ny) = (x, (y + 1) % self.height);
                        result[ny * self.width + nx] = Place::South;
                    } else {
                        result[y * self.width + x] = Place::South;
                    }
                }
            }
        }

        Grid {
            width: self.width,
            height: self.height,
            cells: result
        }
    }

    fn step1(&self) -> Grid {
        let mut mid_step: Vec<Place> = vec![Place::Empty; self.width * self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == Place::East {
                    let (nx, ny) = ((x + 1) % self.width, y);
                    if self.get(nx, ny) == Place::Empty && mid_step[ny * self.width + nx] == Place::Empty {
                        mid_step[ny * self.width + nx] = Place::East;
                    } else {
                        mid_step[y * self.width + x] = Place::East;
                    }
                }
            }
        }

        let mut result = mid_step.clone();

        for y in 0..self.height {
            for x in 0..self.width {
                if self.cells[y * self.width + x] == Place::South {
                    let (nx, ny) = (x, (y + 1) % self.height);
                    if mid_step[ny * self.width + nx] == Place::Empty && result[ny * self.width + nx] == Place::Empty {
                        result[ny * self.width + nx] = Place::South;
                    } else {
                        result[y * self.width + x] = Place::South;
                    }
                }
            }
        }

        Grid {
            width: self.width,
            height: self.height,
            cells: result
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{part1, Grid, Place};

    #[test]
    fn test_part1() {
        assert_eq!(58, part1(&Grid::parse(INPUT2_0)));
    }

    fn print(grid: &Grid) {
        for (i, v) in grid.cells.iter().enumerate() {
            print!("{}", match v {
                Place::South => 'v',
                Place::East => '>',
                Place::Empty => '.'
            });
            if (i + 1) % grid.width == 0 { println!() }
        }
        println!();
    }

    #[test]
    fn test_step() {
        let s0 = Grid::parse(INPUT0_0);
        print(&s0);

        let s = s0.step();
        print(&s);
        assert_eq!(s, Grid::parse(INPUT0_1));

        let s = s.step();
        print(&s);
        assert_eq!(s, Grid::parse(INPUT0_2));

        let s = s.step();
        print(&s);
        assert_eq!(s, Grid::parse(INPUT0_3));

        let s = s.step();
        print(&s);
        assert_eq!(s, Grid::parse(INPUT0_4));
    }

    #[test]
    fn test_step2() {
        let mut prev;
        let mut current = Grid::parse(INPUT2_0);

        print(&current);
        for _i in 0..57 {
            prev = current;
            current = prev.step();
            print(&current);
            assert_ne!(prev, current);
        }

        let next = current.step();
        print(&next);
        assert_eq!(next, current);
    }

    #[test]
    fn test_step3() {
        let current = Grid::parse(INPUT2_0);
        print(&current);

        let current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_1));

        let current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_2));

        let current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_3));

        let current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_4));

        let current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_5));

        let mut current = current;
        for _i in 5..10 {
            current = current.step();
        }
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_10));

        for _i in 10..20 {
            current = current.step();
        }
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_20));

        for _i in 20..30 {
            current = current.step();
        }
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_30));

        for _i in 30..40 {
            current = current.step();
        }
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_40));

        for _i in 40..50 {
            current = current.step();
        }
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_50));

        for _i in 50..55 {
            current = current.step();
        }
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_55));

        current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_56));

        current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_57));

        current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_58));

        current = current.step();
        print(&current);
        assert_eq!(current, Grid::parse(INPUT2_58));

        let next = current.step();
        print(&next);
        assert_eq!(next, current);
    }


    const INPUT0_0: &str = "...>...
.......
......>
v.....>
......>
.......
..vvv..";

    const INPUT0_1: &str = "..vv>..
.......
>......
v.....>
>......
.......
....v..";

    const INPUT0_2: &str = "....v>.
..vv...
.>.....
......>
v>.....
.......
.......";

    const INPUT0_3: &str = "......>
..v.v..
..>v...
>......
..>....
v......
.......";

    const INPUT0_4: &str = ">......
..v....
..>.v..
.>.v...
...>...
.......
v......";

    const INPUT1_0: &str = "v...>>.vv>
.vv>>.vv..
>>.>v>...v
>>v>>.>.v.
v>v.vv.v..
>.>>..v...
.vv..>.>v.
v.v..>>v.v
....v..v.>";

    const INPUT2_0: &str = "v...>>.vv>
.vv>>.vv..
>>.>v>...v
>>v>>.>.v.
v>v.vv.v..
>.>>..v...
.vv..>.>v.
v.v..>>v.v
....v..v.>";

    const INPUT2_1: &str = "....>.>v.>
v.v>.>v.v.
>v>>..>v..
>>v>v>.>.v
.>v.v...v.
v>>.>vvv..
..v...>>..
vv...>>vv.
>.v.v..v.v";

    const INPUT2_2: &str = ">.v.v>>..v
v.v.>>vv..
>v>.>.>.v.
>>v>v.>v>.
.>..v....v
.>v>>.v.v.
v....v>v>.
.vv..>>v..
v>.....vv.";

    const INPUT2_3: &str = "v>v.v>.>v.
v...>>.v.v
>vv>.>v>..
>>v>v.>.v>
..>....v..
.>.>v>v..v
..v..v>vv>
v.v..>>v..
.v>....v..";

    const INPUT2_4: &str = "v>..v.>>..
v.v.>.>.v.
>vv.>>.v>v
>>.>..v>.>
..v>v...v.
..>>.>vv..
>.v.vv>v.v
.....>>vv.
vvv>...v..";

    const INPUT2_5: &str = "vv>...>v>.
v.v.v>.>v.
>.v.>.>.>v
>v>.>..v>>
..v>v.v...
..>.>>vvv.
.>...v>v..
..v.v>>v.v
v.v.>...v.";

    const INPUT2_10: &str = "..>..>>vv.
v.....>>.v
..v.v>>>v>
v>.>v.>>>.
..v>v.vv.v
.v.>>>.v..
v.v..>v>..
..v...>v.>
.vv..v>vv.";

    const INPUT2_20: &str = "v>.....>>.
>vv>.....v
.>v>v.vv>>
v>>>v.>v.>
....vv>v..
.v.>>>vvv.
..v..>>vv.
v.v...>>.v
..v.....v>";

    const INPUT2_30: &str = ".vv.v..>>>
v>...v...>
>.v>.>vv.>
>v>.>.>v.>
.>..v.vv..
..v>..>>v.
....v>..>v
v.v...>vv>
v.v...>vvv";

    const INPUT2_40: &str = ">>v>v..v..
..>>v..vv.
..>>>v.>.v
..>>>>vvv>
v.....>...
v.v...>v>>
>vv.....v>
.>v...v.>v
vvv.v..v.>";

    const INPUT2_50: &str = "..>>v>vv.v
..v.>>vv..
v.>>v>>v..
..>>>>>vv.
vvv....>vv
..v....>>>
v>.......>
.vv>....v>
.>v.vv.v..";

    const INPUT2_55: &str = "..>>v>vv..
..v.>>vv..
..>>v>>vv.
..>>>>>vv.
v......>vv
v>v....>>v
vvv...>..>
>vv.....>.
.>v.vv.v..";

    const INPUT2_56: &str = "..>>v>vv..
..v.>>vv..
..>>v>>vv.
..>>>>>vv.
v......>vv
v>v....>>v
vvv....>.>
>vv......>
.>v.vv.v..";

    const INPUT2_57: &str = "..>>v>vv..
..v.>>vv..
..>>v>>vv.
..>>>>>vv.
v......>vv
v>v....>>v
vvv.....>>
>vv......>
.>v.vv.v..";

    const INPUT2_58: &str = "..>>v>vv..
..v.>>vv..
..>>v>>vv.
..>>>>>vv.
v......>vv
v>v....>>v
vvv.....>>
>vv......>
.>v.vv.v..";
}
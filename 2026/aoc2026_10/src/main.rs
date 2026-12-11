pub mod graphs;
pub mod grid;

use std::collections::HashMap;
use std::fmt::{Display, Formatter, Write};
use crate::graphs::Graph;
use crate::grid::Grid;

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
enum Cell {
    Path,
    Crystal,
    Shelter
}

impl Display for Cell {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Cell::Path => '.',
            Cell::Crystal => '#',
            Cell::Shelter => 'S'
        })
    }
}

impl graphs::Graph for Grid<Cell> {
    type Node = (usize, usize);
    type Edge = ((usize, usize), (usize, usize));
    type Cost = usize;

    fn edges(&self, (x, y): &Self::Node) -> impl Iterator<Item=Self::Edge> {
        let mut res = vec![];
        for (dx, dy) in vec![(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (nx, ny) = (*x as i32 + dx, *y as i32 + dy);
            if nx >= 0 && nx < self.width as i32 &&
                ny >= 0 && ny < self.height as i32 {
                let (nx, ny) = (nx as usize, ny as usize);
                let cell = *self.get(nx, ny);
                if cell == Cell::Path || cell == Cell::Shelter {
                    res.push(((*x, *y), (nx, ny)));
                }
            }
        }

        res.into_iter()
    }

    fn target(&self, (_s, t): &Self::Edge) -> Self::Node { *t }

    fn edge_cost(&self, _edge: &Self::Edge) -> Self::Cost { 1 }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Direction {
    Up,
    Right,
    Down,
    Left
}

impl graphs::Graph for (Grid<Cell>, Vec<(usize, usize)>) {
    type Node = Vec<(usize, usize)>;
    type Edge = (Vec<(usize, usize)>, Direction);
    type Cost = usize;

    fn edges(&self, node: &Self::Node) -> impl Iterator<Item=Self::Edge> {
        vec![Direction::Up, Direction::Right, Direction::Down, Direction::Left]
            .into_iter()
            .map(|d| (node.clone(), d))
    }

    fn target(&self, (r, d): &Self::Edge) -> Self::Node {
        let (dx, dy) = match d {
            Direction::Up => (0, -1),
            Direction::Right => (0, 1),
            Direction::Down => (1, 0),
            Direction::Left => (-1, 0)
        };

        let (g, _) = self;

        r.into_iter().map(|(rx, ry)| {
            if *rx as i32 + dx < 0 || *rx as i32 + dx >= g.width as i32 ||
                *ry as i32 + dy < 0 || *ry as i32 + dy >= g.height as i32 {
                (*rx, *ry)
            } else {
                let (nx, ny) = ((*rx as i32 + dx) as usize, (*ry as i32 + dy) as usize);
                if g.get(nx, ny) == &Cell::Crystal {
                    (*rx, *ry)
                } else {
                    (nx, ny)
                }
            }
        }).collect()
    }

    fn edge_cost(&self, _edge: &Self::Edge) -> Self::Cost {
        1
    }
}

fn parse_all_fields(input: &str) -> Vec<(Grid<Cell>, Vec<(usize, usize)>)> {
    input.split("\n\n").map(parse_single_field).collect()
}

fn parse_single_field(input: &str) -> (Grid<Cell>, Vec<(usize, usize)>) {
    let lines: Vec<&str> = input.lines().collect();
    let height = lines.len();
    let width = lines.first().unwrap().len();
    let cells: Vec<Cell> = lines.iter().flat_map(|&l| l.chars().filter_map(parse_cell)).collect();
    let mut robot_positions = Vec::new();

    for (y, &line) in lines.iter().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '@' {
                robot_positions.push((x, y));
            }
        }
    }

    return (Grid::build(width, height, &cells), robot_positions);

    fn parse_cell(ch: char) -> Option<Cell> {
        match ch {
            'S' => Some(Cell::Shelter),
            '#' => Some(Cell::Crystal),
            '.' => Some(Cell::Path),
            '@' => Some(Cell::Path),
            _ => None
        }
    }
}

fn main() {
    let input = parse_all_fields(include_str!("../input.txt"));
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &Vec<(Grid<Cell>, Vec<(usize, usize)>)>) -> usize {
    let mut res = 1;

    for (grid, robots) in input {
        res *= cost_of_single_field(grid, robots);
    }

    res
}

fn part2(input: &Vec<(Grid<Cell>, Vec<(usize, usize)>)>) -> usize {
    let mut res = 1;

    for (grid, robots) in input {
        res *= p2_cost_of_single_field(grid, robots);
    }

    res
}

fn p2_cost_of_single_field(grid: &Grid<Cell>, robots: &[(usize, usize)]) -> usize {
    let mut robots: Vec<(usize, usize)> = robots.iter().map(|(x, y)| (*x, *y)).collect();
    robots.sort();

    let graph = (grid.clone(), robots.clone());
    let mut shelters: Vec<(usize, usize)> =
        (0..grid.height).flat_map(|y|
            (0..grid.width).filter_map(move |x|
                if *grid.get(x, y) == Cell::Shelter {
                    Some((x, y))
                } else {
                    None
                }
            )
        ).collect();
    shelters.sort();

    let mut pre_calculated_costs = HashMap::new();
    for (cost, coords) in grid.bfs(&shelters, |_| true, |_| false) {
        pre_calculated_costs.insert(coords, cost);
    }


    let initial = vec![robots.clone()];
    let found = graph.a_star(
        &initial,
        |(_, n)| n == &shelters,
        |(_, n)| n == &shelters,
        |n| {
            // n should be ordered by x then y, so are shelters
            // the input fields are split vertically so straight
            // differences between 0-0, 1-1 ... are right for these inputs

            // heuristic 1
            // n.iter().zip(&shelters).map(|((x1, y1), (x2, y2))|
            //     x1.abs_diff(*x2) + y1.abs_diff(*y2)
            // ).max().unwrap_or_default()

            // heuristic 2
            // raw_costs_of_single_field(grid, n).into_iter().max().unwrap_or_default()

            // heuristic 3
            n.iter().map(|n| *pre_calculated_costs.get(n).unwrap()).max().unwrap_or_default()
        });

    let Some((cost, _)) = found.first() else { panic!("No solution found") };

    println!("{cost}");

    *cost
}

fn raw_costs_of_single_field(grid: &Grid<Cell>, robots: &[(usize, usize)]) -> Vec<usize> {
    robots.iter().map(|r|
        grid.bfs(
            &[*r],
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter },
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter })
            .first().unwrap()
            .0
    ).collect()
}

fn cost_of_single_field(grid: &Grid<Cell>, robots: &[(usize, usize)]) -> usize {
    raw_costs_of_single_field(grid, robots).into_iter().sum()
}

#[cfg(test)]
mod test {
    use crate::*;
    use crate::graphs::Graph;

    #[test]
    fn test_part1() {
        let input = parse_all_fields(include_str!("../input-sample.txt"));
        assert_eq!(48384, part1(&input));
    }

    #[test]
    fn test_part2() {
        let input = parse_all_fields(include_str!("../input-sample.txt"));
        assert_eq!(21 * 16 * 34, part2(&input));
    }

    #[test]
    fn test_costs() {
        let input = parse_all_fields(include_str!("../input-sample.txt"));
        let (grid, robots) = &input[0];
        assert_eq!(28, cost_of_single_field(grid, robots));

        let (grid, robots) = &input[1];
        assert_eq!(36, cost_of_single_field(grid, robots));

        let (grid, robots) = &input[2];
        assert_eq!(48, cost_of_single_field(grid, robots));
    }

    #[test]
    fn test_distances() {
        let input = parse_all_fields(include_str!("../input-sample.txt"));
        let (grid, robots) = &input[0];

        let r = robots[0];
        let c = grid.bfs(
            &[r],
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter },
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter });

        let (cost, _) = c.first().unwrap();
        assert_eq!(8, *cost);

        let r = robots[1];
        let c = grid.bfs(
            &[r],
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter },
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter });

        let (cost, _) = c.first().unwrap();
        assert_eq!(8, *cost);

        let r = robots[2];
        let c = grid.bfs(
            &[r],
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter },
            |(_c, (x, y))| { *grid.get(*x, *y) == Cell::Shelter });

        let (cost, _) = c.first().unwrap();
        assert_eq!(12, *cost);
    }
}

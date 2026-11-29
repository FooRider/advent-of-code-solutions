use std::collections::HashSet;

type Point = (i32, i32);
enum Axis { X, Y }
type Fold = (Axis, i32);

fn main() {
    let input = include_str!("../input.txt");
    //let input = include_str!("../input_sample.txt");

    let (points,folds) = input.split_once("\n\n").unwrap();

    let points: Vec<Point> = points.lines()
        .map(|line| {
            let (x, y) = line.split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();

    let folds: Vec<Fold> = folds.lines()
        .map(|line| {
            let (axis, value) = line.split_once('=').unwrap();
            match axis {
                "fold along x" => (Axis::X, value.parse().unwrap()),
                "fold along y" => (Axis::Y, value.parse().unwrap()),
                _ => panic!()
            }
        })
        .collect();

    let folded_points = fold(&folds[0], &points);
    let points_after_first_fold: HashSet<&Point> = HashSet::from_iter(folded_points.iter());
    println!("Part 1: {}", points_after_first_fold.len());

    let mut folded_points = points.clone();
    for f in folds {
        folded_points = fold(&f, &folded_points);
    }
    let points_after_all_folds: HashSet<&Point> = HashSet::from_iter(folded_points.iter());
    let w = points_after_all_folds.iter().map(|(x, y)| x).max().unwrap();
    let h = points_after_all_folds.iter().map(|(x, y)| y).max().unwrap();

    println!("Part 2:");
    for y in 0..=*h {
        for x in 0..=*w {
            let ch = if points_after_all_folds.contains(&(x, y)) { '#' } else { '.' };
            print!("{ch}");
        }
        println!();
    }
}

fn fold((axis, value): &Fold, points: &[Point]) -> Vec<Point> {
    points.iter()
        .map(|(x, y)|
            match (axis, *value, *x, *y) {
                (Axis::X, value, x, y) if (x < value) => (x, y),
                (Axis::Y, value, x, y) if (y < value) => (x, y),
                (Axis::X, value, x, y) => (value - (x - value), y),
                (Axis::Y, value, x, y) => (x, value - (y - value))
            }
        )
        .collect::<Vec<Point>>()
}
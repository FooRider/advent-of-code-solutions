fn main() {
    let input = include_str!("../input.txt");
    //let input = include_str!("../input-sample.txt");

    let input: Vec<(i64, i64)> =
        input.trim().trim_start_matches("target area: ")
        .split(", ")
        .map(|d| d.trim_matches(['x', 'y', '=']).split_once("..").unwrap())
        .map(|(s, e)| (s.parse().unwrap(), e.parse().unwrap()))
        .collect();
    let x_range = input[0];
    let y_range = input[1];

    println!("{:?}", x_range);
    println!("{:?}", y_range);

    let p1 = (-y_range.0)*(-1-y_range.0)/2;
    println!("Part 1: {p1}");

    //let z = does_hit(0, 0, 6, 0, x_range, y_range); return;

    let mut num_hits = 0u64;
    for dy in (y_range.0)..=(-y_range.0) {
        for dx in 0..=(x_range.1) {
            if does_hit(0, 0, dx, dy, x_range, y_range) {
                //println!("Hit: ({dx}, {dy})");
                num_hits += 1;
            }
        }
    }
    println!("Part 2: {num_hits}");
}

fn does_hit(x: i64, y: i64, dx: i64, dy: i64, target_x: (i64, i64), target_y: (i64, i64)) -> bool {
    if x >= target_x.0 && x <= target_x.1
        && y >= target_y.0 && y <= target_y.1 {
        return true;
    }

    if x > target_x.0.max(target_x.1) { return false };
    if y < target_y.0.min(target_y.1) { return false };

    let x = x + dx;
    let y = y + dy;

    let dx = if dx > 0 { dx - 1 } else if dx < 0 { dx + 1} else { 0 };
    let dy = dy - 1;
    does_hit(x,y, dx, dy, target_x, target_y)
}

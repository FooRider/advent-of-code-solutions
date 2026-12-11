pub mod stuff;

use std::collections::HashSet;

#[derive(Debug, Copy, Clone)]
enum Instruction {
    AccPlusX(i64),
    XMinusAcc(i64)
}

// (a, b) -> acc = a * acc + b
type LinearInstruction = (i64, i64);

#[derive(Debug, Copy, Clone)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64)
}

type ConditionalInstruction = (Option<Condition>, Instruction);
type ConditionalLinearInstruction = (Option<Condition>, LinearInstruction);


fn main() {
    let instructions = parse(include_str!("../input.txt"));
    println!("Part 1: {}", part1(&instructions));
    println!("Part 2: {}", part2(&instructions));
}

fn parse(input: &str) -> Vec<ConditionalInstruction> {
    input.lines().map(parse_ci).collect()
}

fn parse_ci(input: &str) -> ConditionalInstruction {
    let parts: Vec<&str> = (&input[6..]).split(' ').collect();
    let instruction = match parts[1] {
        "+" => Instruction::AccPlusX(parts[2].parse().unwrap()),
        "-" => Instruction::XMinusAcc(parts[0].parse().unwrap()),
        _ => panic!("Invalid format")
    };
    let condition: Option<Condition> =
        if parts.len() <= 3 { None } else {
            match parts[5] {
                ">" => Some(Condition::GreaterThan(parts[6].parse().unwrap())),
                "<" => Some(Condition::LessThan(parts[6].parse().unwrap())),
                _ => panic!("Invalid format")
            }
        };

    (condition, instruction)
}

fn evaluate_condition(acc: i64, condition: &Condition) -> bool {
    match condition {
        Condition::LessThan(x) => acc < *x,
        Condition::GreaterThan(x) => acc > *x
    }
}

fn evaluate2(acc: i64, (condition, (a, b)): &(Option<Condition>, LinearInstruction)) -> i64 {
    if let Some(condition) = condition && !evaluate_condition(acc, condition) {
        acc
    } else {
        a * acc + b
    }
}

fn evaluate(acc: i64, (condition, instruction): &ConditionalInstruction) -> i64 {
    if let Some(condition) = condition && !evaluate_condition(acc, condition) {
        acc
    } else {
        match instruction {
            Instruction::AccPlusX(x) => acc + x,
            Instruction::XMinusAcc(x) => x - acc
        }
    }
}

fn back_evaluate_multi(results: HashSet<i64>, ci: &ConditionalInstruction) -> HashSet<i64> {
    let mut res = HashSet::new();
    for r in results {
        for i in back_evaluate(r, ci) {
            res.insert(i);
        }
    }
    println!("Count: {}", res.len());
    res
}

fn back_evaluate(result: i64, (condition, instruction): &ConditionalInstruction) -> HashSet<i64> {
    let before = match instruction {
        Instruction::AccPlusX(x) => result - x,
        Instruction::XMinusAcc(x) => x - result
    };
    let mut res = HashSet::new();

    if let Some(condition) = condition {
        if !evaluate_condition(result, condition) {
            res.insert(result);
        }

        if evaluate_condition(before, condition) {
            res.insert(before);
        }
    } else {
        res.insert(before);
    }

    res
}

fn part1(instructions: &[ConditionalInstruction]) -> i64 {
    instructions.iter().fold(2026, evaluate)
}

fn part2(instructions: &[ConditionalInstruction]) -> i64 {
    let instructions: Vec<ConditionalLinearInstruction> = instructions.iter().map(|(condition, i)| (*condition, to_linear(i))).collect();
    let instructions = simplify(&instructions);


    let target = vec![(2026, 2026)];
    let intervals = instructions.iter().rev().fold(target, back_evaluate_intervals);

    intervals.iter().map(|(a, b)| b + 1 - a).sum()
}

fn to_linear(instruction: &Instruction) -> LinearInstruction {
    match instruction {
        Instruction::AccPlusX(x) => { (1, *x) } // acc = 1 * acc + x
        Instruction::XMinusAcc(x) => { (-1, *x) } // // acc = x - acc => acc = -1 * acc + x
    }
}

fn combine((a0, b0): &LinearInstruction, (a1, b1): &LinearInstruction) -> LinearInstruction {
    // acc1 = a0 * acc0 + b0
    // acc2 = a1 * (a0 * acc0 + b0) + b1
    // acc2 = a1 * a0 * acc0 + (a1 * b0 + b1)
    (a1 * a0, a1 * b0 + b1)
}

fn simplify(instructions: &[ConditionalLinearInstruction]) -> Vec<ConditionalLinearInstruction> {
    let acc: (LinearInstruction, Vec<ConditionalLinearInstruction>) = ((1, 0), Vec::new());

    let (last_instruction, mut instructions) = instructions.iter().fold(acc, |((a, b), instructions), (condition, instruction)| {
        if let Some(condition) = condition {
            let mut instructions = instructions.clone();
            if (1, 0) != (a, b) {
                instructions.push((None, (a, b)));
            }
            instructions.push((Some(*condition), *instruction));
            ((1, 0), instructions)
        } else {
            (combine(&(a, b), instruction), instructions)
        }
    });

    if (1, 0) != last_instruction {
        instructions.push((None, last_instruction));
    }

    instructions
}

type Interval = (i64, i64);

fn back_evaluate_intervals(intervals: Vec<Interval>, &instruction: &ConditionalLinearInstruction) -> Vec<Interval> {
    let res = intervals.iter().flat_map(|i| back_evaluate_interval(*i, instruction)).collect();
    normalise_intervals(res)
}

fn back_evaluate_interval((min, max): Interval, (condition, (a, b)): ConditionalLinearInstruction) -> Vec<Interval> {
    let res ;
    // acc2 = a * acc1 + b
    // acc2 - b = a * acc1
    // (acc2 - b) / a = acc1
    // (acc2 - b) * a = acc1 // a is only -1 or 1
    let c0 = (min - b) * a;
    let d0 = (max - b) * a;

    let c1 = c0.min(d0);
    let d1 = c0.max(d0);

    match condition {
        None => {
            res = vec![(c1, d1)];
        },
        Some(Condition::LessThan(l)) => {
            let didnt_run = intersect_intervals((min, max), (l, i64::MAX));
            let did_run = intersect_intervals((c1, d1), (i64::MIN, l - 1));

            res = vec![didnt_run, did_run].iter().filter_map(|i| *i).collect()
        },
        Some(Condition::GreaterThan(l)) => {
            let didnt_run = intersect_intervals((min, max), (i64::MIN, l));
            let did_run = intersect_intervals((c1, d1), (l + 1, i64::MAX));

            res = vec![didnt_run, did_run].iter().filter_map(|i| *i).collect()
        }
    }

    normalise_intervals(res)
}

fn intersect_intervals((a, b): Interval, (c, d): Interval) -> Option<Interval> {
    if c < a {
        intersect_intervals((c, d), (a, b))
    } else if b < c {
        None
    } else {
        Some((c, b.min(d)))
    }
}

fn normalise_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    if intervals.is_empty() {
        intervals
    } else {
        intervals.sort();

        let mut res = Vec::new();

        let mut current = intervals[0];
        for i in 1..intervals.len() {
            if do_intervals_overlap(current, intervals[i]) {
                current = combine_intervals(current, intervals[i]);
            } else {
                res.push(current);
                current = intervals[i];
            }
        }
        res.push(current);

        res
    }
}

fn do_intervals_overlap((a1, b1): Interval, (a2, b2): Interval) -> bool {
    if a2 < a1 {
        do_intervals_overlap((a2, b2), (a1, b1))
    } else {
        a2 <= b1 + 1
    }
}

fn combine_intervals((a1, b1): Interval, (a2, b2): Interval) -> Interval {
    if a2 < a1 {
        combine_intervals((a2, b2), (a1, b1))
    } else {
        if do_intervals_overlap((a1, b1), (a2, b2)) {
            (a1, b1.max(b2))
        } else {
            panic!("Intervals do not overlap")
        }
    }
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn test_s2() {
        let input1 = parse(include_str!("../input.txt"));
        let input2: Vec<(Option<Condition>, LinearInstruction)> = input1.iter().map(|(condition, i)| (*condition, to_linear(i))).collect();
        let input3 = simplify(&input2);

        for (condition, (a, b)) in input3 {
            if a != 1 && a != -1 { panic!(); }

            let sgn = if a < 0 { "-" } else { "" };

            match condition {
                None => { println!("acc = {sgn}acc + {b};"); },
                Some(Condition::LessThan(l)) => { println!("if acc < {l} {{ acc = {sgn}acc + {b} }}\t\t{}", 2*l - b); },
                Some(Condition::GreaterThan(l)) => { println!("if acc > {l} {{ acc = {sgn}acc + {b} }}\t\t{}", 2*l - b); },
            }
        }
    }

    #[test]
    fn test_simplified() {
        let input1 = parse(include_str!("../input-sample.txt"));
        let input2: Vec<(Option<Condition>, LinearInstruction)> = input1.iter().map(|(condition, i)| (*condition, to_linear(i))).collect();

        let v1 = input1.iter().fold(2026, evaluate);
        let v2 = input2.iter().fold(2026, evaluate2);

        assert_eq!(v1, v2);

        let input3 = simplify(&input2);
        println!("{:?}", input3);

        let v3 = input3.iter().fold(2026, evaluate2);
        assert_eq!(v2, v3);
    }

    #[test]
    fn test_p2() {
        let input = parse(include_str!("../input-sample.txt"));
        assert_eq!(40, part2(&input));
    }

    #[test]
    fn test_back_p1() {
        let input = parse(include_str!("../input-sample.txt"));

        let ci = &input[input.len() - 1];
        let accs = back_evaluate(2026, ci);
        assert_eq!(1, accs.len());
        assert!(accs.contains(&2385));

        let ci = &input[input.len() - 2];
        let accs = back_evaluate(2385, ci);
        println!("{:?}", accs);
        assert_eq!(2, accs.len());
        assert!(accs.contains(&2385));
        assert!(accs.contains(&2384));

        let ci = &input[input.len() - 3];
        let accs = back_evaluate_multi(accs, ci);
        println!("{:?}", accs);
        assert_eq!(2, accs.len());
        assert!(accs.contains(&2385));
        assert!(accs.contains(&2384));

        let ci = &input[input.len() - 4];
        let accs = back_evaluate_multi(accs, ci);
        println!("{:?}", accs);
    }

    #[test]
    fn test_back_p2() {
        let input = parse(include_str!("../input-sample.txt"));
        let expected = vec![412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447,
                            448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477,
                            478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507];
        for e in expected.iter() {
            assert_eq!(2026, input.iter().fold(*e, evaluate));
        }

        let mut target = HashSet::new();
        target.insert(2026);
        let actual = input.iter().rev().fold(target, back_evaluate_multi);
        assert_eq!(expected.len(), actual.len());
        for e in expected {
            assert!(actual.contains(&e))
        }
    }

    #[test]
    fn test_p1() {
        let input = parse(include_str!("../input-sample.txt"));
        assert_eq!(3545, part1(&input));
    }

    #[test]
    fn test() {
        let input = parse(include_str!("../input-sample.txt"));

        let ci0 = input.first().unwrap();
        assert_eq!(evaluate(0, ci0), 48);
        assert_eq!(evaluate(460, ci0), 460);
    }
}

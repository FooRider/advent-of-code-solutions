use std::collections::HashSet;
use num_rational::Rational64;

pub type Equation = (Vec<(usize, Rational64)>, (Rational64, Rational64));

pub fn solve(equations: &[Equation]) -> Vec<(usize, (Rational64, Rational64))> {
    let Some(&max_idx) = equations.iter().filter_map(|e| e.0.iter().map(|(variable, _x)| variable).max()).max() else {panic!("No variables")};

    let mut matrix: Vec<Vec<Rational64>> = Vec::new();

    for (vs, (x, y)) in equations {
        let mut eq: Vec<Rational64> = Vec::new();
        for idx in 0..=max_idx {
            let a = vs.iter()
                .filter_map(|(i, v)| if idx == *i { Some(*v) } else { None } )
                .next()
                .unwrap_or(r(0));
            eq.push(a);
        }
        eq.push(*x);
        eq.push(*y);
        matrix.push(eq);
    }

    gaussian_elimination(&mut matrix);

    //print(&matrix);

    let mut res: Vec<(usize, (Rational64, Rational64))> = Vec::new();
    for i in 0..=max_idx {
        for row in matrix.iter().filter(|row| row[i] == r(1)) {
            let mut fully_determined = true;
            for j in 0..=max_idx { if i != j { if row[j] != Rational64::ZERO { fully_determined = false; } } }
            if fully_determined {
                res.push((i, (row[max_idx + 1], row[max_idx + 2])));
            }
        }
    }

    res
}

fn print(matrix: &Vec<Vec<Rational64>>) {
    for row in matrix {
        for cell in row {
            print!("\t{}/{}", cell.numer(), cell.denom());
        }
        println!()
    }
}

fn gaussian_elimination(matrix: &mut Vec<Vec<Rational64>>) {
    let mut used_row_idxs: HashSet<usize> = HashSet::new();
    for column in 0..(matrix.iter().next().unwrap().len() - 2) {
        if let Some(r_idx0) = matrix.iter().enumerate()
            .filter_map(|(row_idx, row)| if row[column] != Rational64::ZERO && !used_row_idxs.contains(&row_idx) { Some(row_idx) } else { None })
            .next() {

            used_row_idxs.insert(r_idx0);

            let r0 = &mut matrix[r_idx0];
            let p = r0[column];
            for v in r0.iter_mut() { *v /= p; }

            let pivot = matrix[r_idx0].clone();
            for (i, row) in matrix.iter_mut().enumerate() {
                if i == r_idx0 { continue; }
                if row[column] == Rational64::ZERO { continue; }
                let f = row[column];
                for (v, pv) in row.iter_mut().zip(pivot.iter()) {
                    *v -= f * *pv;
                }
            }

            //println!(); print(&matrix);
        }
    }
}

fn r(n: i64) -> Rational64 { Rational64::from_integer(n) }

#[cfg(test)]
mod test {
    use std::collections::HashMap;
    use crate::equations::*;

    #[test]
    fn test_solve1() {
        let equations = vec![
            (vec![(0, r(1))], (r(1), r(1))),
            (vec![(0, r(1)), (1, r(2))], (r(1), r(3))),
            (vec![(1, r(2)), (2, r(1))], (r(1), r(2)))
        ];

        let result = solve(&equations);
        let res: HashMap<usize, (Rational64, Rational64)> = result.into_iter().collect();

        assert_eq!(res[&0], (r(1), r(1)));
        assert_eq!(res[&1], (r(0), r(1)));
        assert_eq!(res[&2], (r(1), r(0)));

    }
}
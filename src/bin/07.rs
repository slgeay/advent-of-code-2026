use core::str;
use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<String> {
    trait TupleOpp {
        fn add(self, rhs: Self) -> Self;
        fn avg(self, rhs: Self) -> Self;
    }
    impl TupleOpp for (i64, i64) {
        fn add(self, rhs: Self) -> Self { (self.0 + rhs.0, self.1 + rhs.1) }
        fn avg(self, rhs: Self) -> Self { ((self.0 + rhs.0) / 2, (self.1 + rhs.1) / 2) }
    }

    let instructions: HashMap<&str, &str> = input.lines().map(|line| line.split_once(" ").unwrap()).collect();
    let mut positions: HashMap<String, (i64, i64)> = HashMap::new();
    fn get_pos (instructions: &HashMap<&str, &str>, positions: &mut HashMap<String, (i64, i64)>, name: &str) -> (i64, i64) {
        if !positions.contains_key(name) {
            let pos = match instructions[name].split(" ").collect_vec().as_slice() {
                    [_, "at", pos] => pos.split_once(",").map(|(x,y)| (x.parse().unwrap(), y.parse().unwrap())).unwrap(),
                    [_, delta, "from", a] => get_pos(&instructions, positions, a).add(delta.split_once(",").map(|(x,y)| (x.parse().unwrap(), y.parse().unwrap())).unwrap()),
                    [_, "between", a, _, b] => get_pos(&instructions, positions, a).avg(get_pos(&instructions, positions, b)),
                    _ => (0, 0)
                };
            positions.insert(String::from(name), pos);
        }
        positions[name]
    }

    let result = get_pos(&instructions, &mut positions, "SHOVEL");
    Some(format!("{:?},{:?}", result.0, result.1))
}

pub fn part_two(input: &str) -> Option<String> {
    enum Expr {
        Add(String, (i64, i64)),
        Sub(String, (i64, i64)),
        Avg(String, String),
        RevAvg(String, String),
    }

    fn parse(pos: &str) -> (i64, i64) {
        pos.split_once(",").map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).unwrap()
    }

    let mut anchors: HashMap<String, (i64, i64)> = HashMap::new();
    let mut relations: Vec<(String, Expr)> = Vec::new();

    for instruction in input.lines() {
        match instruction.split(" ").collect_vec().as_slice() {
            [name, _, "at", coords] => {
                anchors.insert(name.to_string(), parse(coords));
            },
            [name, _, delta, "from", a] => {
                let delta = parse(delta);
                relations.push((name.to_string(), Expr::Add(a.to_string(), delta)));
                relations.push((a.to_string(), Expr::Sub(name.to_string(), delta)));
            },
            [name, _, "between", a, _, b] => {
                relations.push((name.to_string(), Expr::Avg(a.to_string(), b.to_string())));
                relations.push((a.to_string(), Expr::RevAvg(name.to_string(), b.to_string())));
                relations.push((b.to_string(), Expr::RevAvg(name.to_string(), a.to_string())));
            },
            _ => {}
        }
    }

    let mut unknowns: Vec<String> = Vec::new();
    for (target, expr) in &relations {
        if !anchors.contains_key(target) {
            unknowns.push(target.clone());
        }
        match expr {
            Expr::Add(a, _) | Expr::Sub(a, _) => {
                if !anchors.contains_key(a) { unknowns.push(a.clone()); }
            },
            Expr::Avg(a, b) | Expr::RevAvg(a, b) => {
                if !anchors.contains_key(a) { unknowns.push(a.clone()); }
                if !anchors.contains_key(b) { unknowns.push(b.clone()); }
            },
        }
    }
    unknowns.sort();
    unknowns.dedup();
    let num_unknowns = unknowns.len();
    let unknown_index: HashMap<&str, usize> =
        unknowns.iter().enumerate().map(|(i, s)| (s.as_str(), i)).collect();

    let mut equations: Vec<(Vec<f64>, f64, f64)> = Vec::new();
    for (target, expr) in &relations {
        let (terms, mut rhs_x, mut rhs_y): (Vec<(&str, f64)>, f64, f64) = match expr {
            Expr::Add(a, delta) => (
                vec![(target.as_str(), 1.0), (a.as_str(), -1.0)],
                delta.0 as f64, delta.1 as f64,
            ),
            Expr::Sub(a, delta) => (
                vec![(target.as_str(), 1.0), (a.as_str(), -1.0)],
                -(delta.0 as f64), -(delta.1 as f64),
            ),
            Expr::Avg(a, b) => (
                vec![(target.as_str(), 2.0), (a.as_str(), -1.0), (b.as_str(), -1.0)],
                0.0, 0.0,
            ),
            Expr::RevAvg(a, b) => (
                vec![(target.as_str(), 1.0), (a.as_str(), -2.0), (b.as_str(), 1.0)],
                0.0, 0.0,
            ),
        };

        let mut coefficients = vec![0.0; num_unknowns];
        let mut has_unknown = false;
        for (name, coefficient) in &terms {
            match unknown_index.get(name) {
                Some(&i) => { coefficients[i] += coefficient; has_unknown = true; },
                None => {
                    if let Some(point) = anchors.get(*name) {
                        rhs_x -= coefficient * point.0 as f64;
                        rhs_y -= coefficient * point.1 as f64;
                    }
                },
            }
        }
        if has_unknown {
            equations.push((coefficients, rhs_x, rhs_y));
        }
    }

    fn rescale(equation: &mut (Vec<f64>, f64, f64)) {
        let max = equation.0.iter().fold(0.0f64, |acc, v| acc.max(v.abs()))
            .max(equation.1.abs()).max(equation.2.abs());
        if max > 0.0 && max.is_finite() {
            for v in &mut equation.0 { *v /= max; }
            equation.1 /= max; equation.2 /= max;
        }
    }

    let num_equations = equations.len();
    let mut pivot_columns: Vec<usize> = Vec::new();
    let mut next_pivot_row = 0;
    for column in 0..num_unknowns {
        match (next_pivot_row..num_equations)
            .filter(|&i| equations[i].0[column].is_finite() && equations[i].0[column].abs() > 1e-9)
            .max_by(|a, b| equations[*a].0[column].abs().total_cmp(&equations[*b].0[column].abs()))
        {
            Some(p) => {
                equations.swap(next_pivot_row, p);
                let pivot_val = equations[next_pivot_row].0[column];
                for j in 0..num_unknowns { equations[next_pivot_row].0[j] /= pivot_val; }
                equations[next_pivot_row].1 /= pivot_val;
                equations[next_pivot_row].2 /= pivot_val;

                for i in 0..num_equations {
                    if i != next_pivot_row && equations[i].0[column].abs() > 1e-9 {
                        let factor = equations[i].0[column];
                        for j in 0..num_unknowns {
                            equations[i].0[j] -= factor * equations[next_pivot_row].0[j];
                        }
                        equations[i].1 -= factor * equations[next_pivot_row].1;
                        equations[i].2 -= factor * equations[next_pivot_row].2;
                        rescale(&mut equations[i]);
                    }
                }
                pivot_columns.push(column);
                next_pivot_row += 1;
            },
            None => {}
        }
    }

    let x_col = unknowns.iter().position(|s| s == "X")?;
    if !pivot_columns.contains(&x_col) {
        return None;
    }
    let (_, rhs_x, rhs_y) = &equations[pivot_columns.iter().position(|&c| c == x_col).unwrap()];

    Some(format!("{:?},{:?}", rhs_x.round() as u64, rhs_y.round() as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("10185,13797")));
    }

    #[test]
    fn test_part_two() {
        // lol no
    }
}

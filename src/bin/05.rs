use std::{collections::{HashSet, VecDeque}, format};

use itertools::{Itertools, repeat_n};
use regex::regex;

advent_of_code::solution!(5);

fn solve(value: u64, key: &str) -> u64 {
    match regex!(r"\[(\d?)(/|\*|->)?(.+)\]").captures( key).unwrap().iter().flatten().map(|m| m.as_str()).collect::<Vec<&str>>().as_slice() {
        ["[bksp]",_,_] => value / 10,
        ["[oct]",_,_] => format!("{:o}", value).parse().unwrap(),
        [_,"",a] => value * 10 + &a.parse().unwrap(),
        [_,"","*",a] => value * &a.parse().unwrap(),
        [_,"","/",a] => value / &a.parse().unwrap(),
        [_,a,"->",b] => format!("{:?}", value).replace(a, b).parse().unwrap(),
        _ => 0
    }
}

fn solve_rec(value: u64, keys: &mut VecDeque<&str>) -> u64 {
    if keys.is_empty() {
        return value;
    }
    solve_rec(solve(value, keys.pop_front().unwrap()), keys)

}

pub fn part_one(input: &str) -> Option<u64> {
    let input_iter = input.split(" ").into_iter();
    let mut combinations:Vec<VecDeque<&str>> = Vec::new();
    for k in 0..4 {
        combinations.extend(repeat_n(input_iter.clone(), k).multi_cartesian_product().map(VecDeque::from));
    }
    Some(combinations.iter_mut().map(|keys|solve_rec(0, keys)).collect::<HashSet<_>>().iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let keys = input.split(" ");
    let mut set :HashSet<u64> = HashSet::new();
    let mut queue : VecDeque<u64>= VecDeque::new();
    set.insert(0);
    queue.push_back(0);
    while !queue.is_empty() {
        let value = queue.pop_front().unwrap();
        for key in keys.clone() {
            let new_value = solve(value, key);
            if new_value < 10000 && !set.contains(&new_value) {
                set.insert(new_value);
                queue.push_back(new_value);
            }
        }
    }
    Some(set.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}

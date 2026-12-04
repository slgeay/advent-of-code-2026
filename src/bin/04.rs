use std::{collections::HashSet, vec};
use itertools::Itertools;
use regex::Regex;
advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines().into_iter().map(|line|
     {

        let reg = Regex::new(&*("^".to_string() + &*line.replace("?", ".") + "$")).unwrap();
        let chars = line.chars();
        let mut charset: HashSet<_> = chars.clone().into_iter().collect();
        if charset.len() == 1 {
            return 1
        }
        charset.remove(&'?');

        let mut queue = vec![String::from("")];
        for char in chars {
            let mut new_queue: Vec<String> = vec![];
            for pattern in queue.iter() {
                for letter in if char == '?' { charset.clone() } else { HashSet::from([char]) } {
                    let new_pattern = format!("{}{}", pattern, letter);
                    let mut repeated = new_pattern.repeat(line.len() / new_pattern.len() +1);
                    repeated.truncate(line.len());
                    if reg.is_match(&*repeated) {
                        return new_pattern.len() as u64
                    }
                    new_queue.push(new_pattern);
                }
            }
            queue = new_queue;
        }
        return line.len() as u64
    }).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let line = input.replace("\n","");
    let chars = line.chars();
    let mut charset: HashSet<_> = chars.clone().into_iter().collect();
    charset.remove(&'?');

    let indices: Vec<HashSet<usize>> = charset.iter().map(|c| line.match_indices(*c).map(|(i, _)|i+1).collect()).collect();

    for size in charset.len()..line.len() {
        let modulo_indices: Vec<HashSet<usize>> = indices.iter().map(|set| set.iter().map(|i| i % size).collect()).collect();
        if modulo_indices.iter().flatten().cloned().collect::<HashSet<_>>().len() == modulo_indices.iter().map(|set|Vec::from_iter(set)).flatten().collect_vec().len() {
            return Some(size as u64)
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}

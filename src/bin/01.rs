advent_of_code::solution!(1);
use std::{cmp::Ordering, collections::HashMap, vec};

fn helper(input: &str, ordering: Ordering) -> Option<u64> {
    let mut frequencies: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        *frequencies.entry(line.parse().unwrap()).or_insert(0) += 1;
    }

    let mut best: Vec<(u64, usize)> = vec![(0, 0), (0, 0), (0, 0)];

    for frequency in frequencies {
        if best[0].1 == 0 || frequency.1.cmp(&best[0].1) == ordering {
            best[2] = best[1];
            best[1] = best[0];
            best[0] = frequency;
        }
        else if best[1].1 == 0 || frequency.1.cmp(&best[1].1) == ordering {
            best[2] = best[1];
            best[1] = frequency;
        }
        else if best[2].1 == 0 || frequency.1.cmp(&best[2].1) == ordering {
            best[2] = frequency;
        }
    }
    Some(best.iter().fold(1, |acc, f| acc * f.0))
}

pub fn part_one(input: &str) -> Option<u64> {
    helper(input, Ordering::Greater)
}

pub fn part_two(input: &str) -> Option<u64> {
    helper(input, Ordering::Less)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}

advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let mut split = input.split_whitespace();
    let (mut seed, start, length) = (split.nth(1).unwrap().to_string(), split.nth(2)?.parse::<usize>().unwrap() - 1, split.nth(2)?.parse::<usize>().unwrap());
    let (mut round, end) = (0, start + length);

    while seed.len() < end {
        seed.push_str(&seed.clone()[round..(round<<1)+1].chars().rev().collect::<String>());
        round += 1;
    }

    Some(seed[start..end].to_string())
}

pub fn part_two(input: &str) -> Option<String> {
    let mut split = input.split_whitespace();
    let (seed, start, length) = (split.nth(1).unwrap().to_string(), 10u64.pow(14) + split.nth(2)?.parse::<u64>().unwrap(), split.nth(2)?.parse::<u64>().unwrap());
    let seed_len = seed.len() as u64;
    let mut result = "".to_string();

    for i in 0..length {
        let mut index = start + i;
        while index > seed_len {
            let x = index - seed_len;
            let n = ((2*x) as f64).sqrt().round() as u64;
            let m = n * (n + 1) / 2;
            let delta = m - x;
            index = n + delta;
        }
        result.push(seed.chars().nth((index-1) as usize)?);
    }

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}

advent_of_code::solution!(2);

const PATTERN:&str = "roygbv";

pub fn part_one(input: &str) -> Option<u64> {
    let (_, distance) = input
        .trim()
        .chars()
        .into_iter()
        .fold(
            (0, 0 as u64),
            |(position, distance ), char| {
                let next_position = PATTERN.find(char).unwrap();
                (next_position, distance + 1 + ((6 + next_position as i8 - (position + 1) as i8) % 6) as u64)
            }
        )
    ;
    Some(distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(6 * input.trim().len() as u64 - PATTERN.chars().fold(0, |acc, char| acc + input.contains(char) as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(37));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(55));
    }
}

use itertools::Itertools;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let d = input.find("\n").unwrap()+1;
    let mut s = 0;

    for y in 0..d-1 {
        for c in input[y*d..(y+1)*d].match_indices("#").map(|(i, _)| i).collect_vec().iter().combinations(2).collect_vec() {
            let y2 = y+c[1]-c[0];
            if y2 < d-1
                && &input[y2*d+c[0]..y2*d+c[0]+1] == "#"
                && &input[y2*d+c[1]..y2*d+c[1]+1] == "#"
            {
                s += 1;
            }
        }
    }
    Some(s)
}

pub fn part_two(input: &str) -> Option<u64> {
    let d = input.find("\n").unwrap() as i64+1;
    let n = input.len();
    let mut s = 0;

    for c in input.match_indices("#").map(|(i, _)| i  as i64).collect_vec().iter().combinations(2).collect_vec() {
        let (x, y) = (c[1]%d-c[0]%d, c[1]/d-c[0]/d);
        let z = x*d-y;
        let (a, b) = ((c[0]+z) as usize, (c[1]+z) as usize);
        if z > 0 && b < n && c[0]%d >= y
            && &input[a..a+1] == "#"
            && &input[b..b+1] == "#"
        {
            s += 1;
        }
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}

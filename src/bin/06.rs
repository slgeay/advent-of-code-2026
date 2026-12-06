use std::{collections::{HashMap, HashSet}};

advent_of_code::solution!(6);

#[cfg(not(test))]
const TRIANGULATION: [(u64, (i64, i64)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
#[cfg(test)]
const TRIANGULATION: [(u64, (i64, i64)); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

#[cfg(not(test))]
const TARGET: u64 = 2026;
#[cfg(test)]
const TARGET: u64 = 7;

trait TupleOpp {
    fn add(self, rhs: Self) -> Self;
    fn sub(self, rhs: Self) -> Self;
}
impl TupleOpp for (i64, i64) {
    fn add(self, rhs: Self) -> Self { (self.0 + rhs.0, self.1 + rhs.1) }
    fn sub(self, rhs: Self) -> Self { (self.0 - rhs.0, self.1 - rhs.1) }
}

fn get_lights(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut lights: HashMap<u64, HashSet<u64>> = HashMap::new();
    for line in input.lines() {
        let mut split = line.split(|c| "-,".contains(c));
        let a: u64 = split.next().unwrap().parse().unwrap();
        for b in split.map(|s| s.parse::<u64>().unwrap()) {
            if let Some(set) = lights.get_mut(&a) {
                set.insert(b);
            } else {
                lights.insert(a, HashSet::from([b]));
            }
            if let Some(set) = lights.get_mut(&b) {
                set.insert(a);
            } else {
                lights.insert(b, HashSet::from([a]));
            }
        }
    }
    lights
}

pub fn part_one(input: &str) -> Option<u64> {
    let lights = get_lights(input);
    let mut borders: HashMap<u64, HashSet<u64>> = lights.iter().filter(|(_, set)| set.len() < 4).map(|(&light, set)| (light, set.clone())).collect();
    while borders.len() > 1 {
        let mut inner_borders: HashMap<u64, HashSet<u64>> = HashMap::new();
        for (_, set) in borders.clone() {
            for neighbour in set {
                if !borders.contains_key(&neighbour) {
                    inner_borders.insert(neighbour, lights[&neighbour].iter().filter(|&neighbours_neighbour| !borders.contains_key(neighbours_neighbour)).copied().collect());
                }
            }
        }
        borders = inner_borders;
    }
    Some(*borders.keys().next().unwrap())
}

pub fn part_two(input: &str) -> Option<String> {
    let lights = get_lights(input);
    let mut borders: HashMap<u64, HashSet<u64>> = lights.iter().filter(|(_, set)| set.len() < 4).map(|(&light, set)| (light, set.clone())).collect();
    let mut corners: HashMap<u64, HashSet<u64>> = borders.iter().filter(|(_, set)| set.len() < 3).map(|(&light, set)| (light, set.clone())).collect();
    let mut coordonates: HashMap<u64, (i64, i64)> = HashMap::new();
    let mut corner = *corners.keys().next().unwrap();

    let deltas = [((0, 1), (1, 0)), ((1, 0), (0, -1)), ((0, -1), (-1, 0)), ((-1, 0), (0, 1))];

    coordonates.insert(corner, (0, 0));
    let mut border_coordinates;
    let mut border;

    while borders.len() > 1 {
        let mut inner_borders: HashMap<u64, HashSet<u64>> = HashMap::new();
        let mut inner_corner = corner;
        for dir in 0..4 {
            border_coordinates = coordonates[&corner];
            border = *borders[&corner].iter().next().unwrap();
            borders.get_mut(&border).unwrap().remove(&corner);
            coordonates.insert(border, border_coordinates.add(deltas[dir].0));
            while !corners.contains_key(&border) {
                let mut next_border = border;
                let border_coordinates = coordonates[&border];
                for neighbour in borders[&border].clone() {
                    if borders.contains_key(&neighbour) {
                        borders.get_mut(&neighbour).unwrap().remove(&border);
                        coordonates.insert(neighbour, border_coordinates.add(deltas[dir].0));
                        next_border = neighbour;
                    } else {
                        inner_borders.insert(neighbour, lights[&neighbour].iter().filter(|&neighbours_neighbour| !borders.contains_key(neighbours_neighbour)).copied().collect());
                        coordonates.insert(neighbour, border_coordinates.add(deltas[dir].1));
                        inner_corner = neighbour;
                    }
                }
                border = next_border;
            }
            corner = border;
        }
        borders = inner_borders;
        corners = borders.iter().filter(|(_, set)| set.len() < 3).map(|(&light, set)| (light, set.clone())).collect();
        corner = inner_corner;

    }

    let n = (lights.len() as f64).sqrt() as i64;
    let transform: [fn(i64, (i64, i64)) -> (i64, i64); 8]  = [
        |_, (x, y)| (x, y),
        |_, (x, y)| (y, x),
        |n, (x, y)| (n-1-x, y),
        |n, (x, y)| (y, n-1-x),
        |n, (x, y)| (x, n-1-y),
        |n, (x, y)| (n-1-y, x),
        |n, (x, y)| (n-1-x, n-1-y),
        |n, (x, y)| (n-1-y, n-1-x),

    ];
    for i in 0..8 {
        let deltas: [(i64, i64); 3] = std::array::from_fn(|j| transform[i](n, coordonates[&TRIANGULATION[j].0]).sub(TRIANGULATION[j].1));

        if deltas[0] == deltas[1] && deltas[1] == deltas[2] {
            let result = transform[i](n, coordonates[&TARGET]).sub(deltas[0]);
            return Some(format!("{:?},{:?}", result.0, result.1))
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
        assert_eq!(result, Some(7));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("12,22")));
    }
}

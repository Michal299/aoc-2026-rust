use std::{collections::HashMap, fs, iter::Map};

fn main() {
    let input = fs::read_to_string("input/day01.txt").expect("read input");
    let ids: Vec<u32> = input
        .lines()
        .map(|f| f.parse::<u32>().expect("Oh no"))
        .collect();

    // Part 1
    let part1 = solve_part1(&ids);
    println!("Part 1: {}", part1);
    // Part 2
    let part2 = solve_part2(&ids);
    println!("Part 2: {}", part2);
}

fn solve_part1(input: &[u32]) -> u32 {
    let mut frequency_map: HashMap<u32, u32> = HashMap::new();

    for id in input {
        *frequency_map.entry(*id).or_insert(0) += 1;
    }

    let mut ids: Vec<(&u32, &u32)> = frequency_map.iter().collect();
    ids.sort_by(|a, b| b.1.cmp(a.1));

    ids.iter().take(3).map(|f| *f.0).product()
}

fn solve_part2(input: &[u32]) -> u32 {
    let mut frequency_map: HashMap<u32, u32> = HashMap::new();

    for id in input {
        *frequency_map.entry(*id).or_insert(0) += 1;
    }

    let mut ids: Vec<(&u32, &u32)> = frequency_map.iter().collect();
    ids.sort_by(|a, b| a.1.cmp(b.1));

    ids.iter().take(3).map(|f| *f.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = fs::read_to_string("input/day01_part1_test.txt").expect("read input");
        let ids: Vec<u32> = input
            .lines()
            .map(|f| f.parse::<u32>().expect("Oh no"))
            .collect();

        assert_eq!(solve_part1(&ids), 186276);
    }

    #[test]
    fn test_part2() {
        let input = fs::read_to_string("input/day01_part1_test.txt").expect("read input");
        let ids: Vec<u32> = input
            .lines()
            .map(|f| f.parse::<u32>().expect("Oh no"))
            .collect();
        assert_eq!(solve_part2(&ids), 193050);
    }
}

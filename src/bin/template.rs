use std::fs;

fn main() {
    let input = fs::read_to_string("input/dayX.txt").expect("read input");

    // Part 1
    let part1 = solve_part1(&input);
    println!("Part 1: {}", part1);
    // Part 2
    let part2 = solve_part2(&input);
    println!("Part 2: {}", part2);
}

fn solve_part1(input: &str) -> i32 {
    todo!()
}

fn solve_part2(input: &str) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "";
        assert_eq!(solve_part1(&input), 0);
    }

    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(solve_part2(&input), 0);
    }
}

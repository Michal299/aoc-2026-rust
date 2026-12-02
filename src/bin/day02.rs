use std::fs;

enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl WaypointColor {
    fn symbol(&self) -> char {
        match self {
            WaypointColor::Red => 'r',
            WaypointColor::Orange => 'o',
            WaypointColor::Yellow => 'y',
            WaypointColor::Green => 'g',
            WaypointColor::Blue => 'b',
            WaypointColor::Violet => 'v',
        }
    }

    fn get_by_symbol(symbol: char) -> Self {
        match symbol {
            'r' => WaypointColor::Red,
            'o' => WaypointColor::Orange,
            'y' => WaypointColor::Yellow,
            'g' => WaypointColor::Green,
            'b' => WaypointColor::Blue,
            'v' => WaypointColor::Violet,
            _ => panic!("Unknown WaypointColor symbol"),
        }
    }

    fn distance_value(&self) -> i8 {
        match self {
            WaypointColor::Red => 6,
            WaypointColor::Orange => 1,
            WaypointColor::Yellow => 2,
            WaypointColor::Green => 3,
            WaypointColor::Blue => 4,
            WaypointColor::Violet => 5,
        }
    }
}

struct WaypointPath {
    base: Vec<WaypointColor>,
    position: usize,
}

impl WaypointPath {
    fn default() -> Self {
        let base_path = vec![
            WaypointColor::Red,
            WaypointColor::Orange,
            WaypointColor::Yellow,
            WaypointColor::Green,
            WaypointColor::Blue,
            WaypointColor::Violet,
        ];
        WaypointPath {
            base: base_path,
            position: 0,
        }
    }

    fn move_to_waypoint(&mut self, symbol: char) -> u32 {
        let target_waypoint = WaypointColor::get_by_symbol(symbol);
        let mut steps = 1;
        let mut current_symbol = self.next();
        while current_symbol.symbol() != target_waypoint.symbol() {
            current_symbol = self.next();
            steps += 1;
        }

        return steps;
    }

    fn next(&mut self) -> &WaypointColor {
        if self.position == (self.base.len() - 1) {
            self.position = 0;
        } else {
            self.position += 1;
        }
        return &self.base[self.position];
    }
}

fn main() {
    let input = fs::read_to_string("input/day02.txt").expect("read input");

    // Part 1
    let part1 = solve_part1(&input);
    println!("Part 1: {}", part1);
    // Part 2
    let part2 = solve_part2(&input);
    println!("Part 2: {}", part2);
}

fn solve_part1(input: &str) -> u32 {
    let mut waypoint_path = WaypointPath::default();
    let mut step_counter = 0;
    for symbol in input.chars() {
        step_counter += waypoint_path.move_to_waypoint(symbol)
    }
    return step_counter;
}

fn solve_part2(input: &str) -> u32 {
    let rearrange = rearrange_program(input);
    solve_part1(&rearrange)
}

fn rearrange_program(input: &str) -> String {
    let mut program_symbols: Vec<WaypointColor> = input
        .chars()
        .map(|s| WaypointColor::get_by_symbol(s))
        .collect();
    program_symbols.sort_by(|a, b| b.distance_value().cmp(&a.distance_value()));
    let program: String = program_symbols.iter().map(|s| s.symbol()).collect();
    return program;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = "obbvb";
        assert_eq!(solve_part1(&input), 16);
    }

    #[test]
    fn test_part1_2() {
        let input = "roygbv";
        assert_eq!(solve_part1(&input), 11);
    }

    #[test]
    fn test_part1_3() {
        let input = "vbgyor";
        assert_eq!(solve_part1(&input), 30);
    }

    #[test]
    fn test_part1_4() {
        let input = "vvvvvv";
        assert_eq!(solve_part1(&input), 35);
    }

    #[test]
    fn test_part2_1() {
        let input = "rybryb";
        assert_eq!(solve_part2(&input), 32);
    }

    #[test]
    fn test_part2_2() {
        let input = "vrvbvg";
        assert_eq!(solve_part2(&input), 33);
    }

    #[test]
    fn test_part2_3() {
        let input = "groovyyoyo";
        assert_eq!(solve_part2(&input), 55);
    }

    #[test]
    fn test_part2_4() {
        let input = "roygbvroygbvroygbv";
        assert_eq!(solve_part2(&input), 103);
    }
}

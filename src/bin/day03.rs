use std::fs;

#[derive(Debug, PartialEq, Eq)]
enum MapField {
    Empty = 0,
    Tree = 1,
}

impl MapField {
    fn get_by_symbol(symbol: &char) -> Self {
        match symbol {
            '#' => Self::Tree,
            '.' => Self::Empty,
            _ => panic!("Unsupported symbol: \"{}\"", symbol),
        }
    }
}
struct MapOfTrees {
    fields: Vec<Vec<MapField>>,
    width: usize,
    height: usize,
    rotation: usize,
}

impl MapOfTrees {
    fn parse(input: &str) -> Self {
        let mut fields: Vec<Vec<MapField>> = Vec::new();
        let mut width = 0;
        let mut height = 0;

        for line in input.lines() {
            let mut row: Vec<MapField> = Vec::new();
            for symbol in line.trim().chars() {
                let field = MapField::get_by_symbol(&symbol);
                row.push(field);
            }
            width = row.len();
            height += 1;
            fields.push(row);
        }

        MapOfTrees {
            fields: fields,
            width: width,
            height: height,
            rotation: 0,
        }
    }

    fn get(&self, (x, y): (usize, usize)) -> &MapField {
        let rotated_x = x;
        let rotated_y = y;
        self.fields
            .get(rotated_y)
            .and_then(|row| row.get(rotated_x))
            .expect("Requested field outside of the map")
    }
}

struct Mask {
    size: usize,
    rotation: usize,
}

impl Mask {
    fn new(size: usize) -> Self {
        if size <= 1 {
            panic!("Incorrect mask size. Minimum size is 2")
        }
        return Mask { size, rotation: 0 };
    }

    fn match_to_map_at_position(&self, map: &MapOfTrees, (x, y): (usize, usize)) -> bool {
        if x >= map.width || y >= map.height {
            false;
        }

        let corners = vec![
            (x + self.rotation, y),
            (x + self.size - 1, y + self.rotation),
            (x, y + self.size - 1 - self.rotation),
            (x + self.size - 1 - self.rotation, y + self.size - 1),
        ];
        corners
            .iter()
            .all(|corner| map.get(*corner) == &MapField::Tree)
    }

    fn rotate_left(&mut self, steps: usize) {
        self.rotation = steps
    }

    fn max_rotations(&self) -> usize {
        self.size - 2
    }
}

fn main() {
    let input = fs::read_to_string("input/day03.txt").expect("read input");
    let map = MapOfTrees::parse(&input);

    // Part 1
    let part1 = solve_part1(&map);
    println!("Part 1: {}", part1);
    // Part 2
    let part2 = solve_part2(&map);
    println!("Part 2: {}", part2);
}

fn solve_part1(input: &MapOfTrees) -> usize {
    let masks = generate_masks(input);
    let mut counter = 0;
    for mask in masks {
        counter += count_mask_match(&mask, input);
    }
    counter
}

fn generate_masks(input: &MapOfTrees) -> Vec<Mask> {
    let max_size = input.height.min(input.width);

    (2..=max_size)
        .into_iter()
        .map(|size| Mask::new(size))
        .collect()
}

fn count_mask_match(mask: &Mask, map: &MapOfTrees) -> usize {
    let mut counter = 0;
    for y in 0..=(map.height - mask.size) {
        for x in 0..=(map.width - mask.size) {
            if mask.match_to_map_at_position(map, (x, y)) {
                counter += 1;
            }
        }
    }
    return counter;
}

fn solve_part2(input: &MapOfTrees) -> usize {
    let masks = generate_masks(input);
    let mut counter = 0;
    for mut mask in masks {
        for states in 0..=mask.max_rotations() {
            mask.rotate_left(states);
            counter += count_mask_match(&mask, input);
        }
    }
    counter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = "#...#
        .....
        .....
        .....
        #...#";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 1);
    }

    #[test]
    fn test_part1_2() {
        let input = ".#..#
        .....
        .....
        .#..#
        .....";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 1);
    }

    #[test]
    fn test_part1_3() {
        let input = ".....
        .....
        .##..
        .##..
        .....";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 1);
    }

    #[test]
    fn test_part1_4() {
        let input = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 1);
    }

    #[test]
    fn test_part1_5() {
        let input = "#..#
        .##.
        .##.
        #..#";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 2);
    }

    #[test]
    fn test_part1_6() {
        let input = "#...#
        .....
        ..#.#
        .....
        #.#.#";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 2);
    }

    #[test]
    fn test_part1_7() {
        let input = "#...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 2);
    }

    #[test]
    fn test_part1_8() {
        let input = ".##..
        .##.#
        .....
        #.##.
        ..##.";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 2);
    }

    #[test]
    fn test_part1_9() {
        let input = "#.#.#
        .....
        #.#.#
        .....
        #.#.#";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 5);
    }

    #[test]
    fn test_part1_10() {
        let input = "#####
        #####
        #####
        #####
        #####";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part1(&map), 30);
    }

    #[test]
    fn test_part2() {
        let input = ".#...
        ....#
        .....
        #....
        ...#.";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part2(&map), 1);
    }

    #[test]
    fn test_part2_2() {
        let input = "..#..
        .....
        #...#
        .....
        ..#..";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part2(&map), 1);
    }

    #[test]
    fn test_part2_3() {
        let input = "....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part2(&map), 1);
    }

    #[test]
    fn test_part2_4() {
        let input = "..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part2(&map), 6);
    }

    #[test]
    fn test_part2_5() {
        let input = "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";
        let map = MapOfTrees::parse(&input);
        assert_eq!(solve_part2(&map), 6);
    }
}

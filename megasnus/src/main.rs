use std::fs;
use std::collections::HashSet;
const INPUT_FILE : &str = "input.txt";

enum Direction {
    North,
    East,
    South,
    West
}


impl Direction {
    fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North
        }
    }

    fn turn_left(self) -> Direction {
        match self {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        }
    }

    fn delta(&self) -> (i32, i32) {
        match self {
            Direction::North => (0, 1),
            Direction::East => (1, 0),
            Direction::South => (0, -1),
            Direction::West => (-1, 0),
        }
    }
}


fn snus_map(coordinates: &HashSet<(i32, i32)>, directions: &Vec<String>) -> usize {

    let mut visited: HashSet<(i32, i32)> = HashSet::new();

    let mut current_coord: (i32, i32) = (0,0);

    visited.insert(current_coord);

    let mut direction = Direction::North;

    for d in directions {
        match d.as_str() {
            "GÅ" => {
                let (dx, dy) = direction.delta();
                current_coord = (current_coord.0 + dx, current_coord.1 + dy);
            }
            "HÖGER" => {
                direction = direction.turn_right();

            }
            "VÄNSTER" => {
                direction = direction.turn_left();

            }
            _ => panic!("Unknown direction {}", d),
        }
        visited.insert(current_coord);
    }
    visited.intersection(coordinates)
        .count()
}

fn main() {
    let coordinates: Vec<(i32, i32)> = fs::read_to_string(INPUT_FILE)
        .expect("Failed to read file")
        .lines()
        .take(10_000)
        .filter_map(|line| {
            let mut parts = line.split(',');
            let x = parts.next()?.trim().parse::<i32>().ok()?;
            let y = parts.next()?.trim().parse::<i32>().ok()?;
            Some((x, y))
        })
        .collect();

    let coordinates: HashSet<(i32, i32)> = coordinates
        .into_iter()
        .collect();

    let directions: Vec<String> = fs::read_to_string(INPUT_FILE)
        .expect("failed to read file")
        .lines()
        .skip(10_001)
        .map(String::from)
        .collect();



    let total_snus = snus_map(&coordinates, &directions);

    println!("{}", total_snus);
}

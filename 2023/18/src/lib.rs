use common::utils::pick_area;
use common::{Answer, Coordinates, Direction};

type IntType = i64;
type Coords = Coordinates<IntType>;

fn create_vertices(instructions: &[(Direction, IntType)]) -> Vec<Coords> {
    let mut pos = (0, 0).into();
    let mut coords = vec![pos];

    instructions.iter().for_each(|&(dir, dist)| {
        let movement: Coords = match dir {
            Direction::Left => (-dist, 0).into(),
            Direction::Right => (dist, 0).into(),
            Direction::Up => (0, -dist).into(),
            Direction::Down => (0, dist).into(),
        };

        pos = pos + movement;
        coords.push(pos);
    });

    coords
}

fn parse_dir(s: &str) -> Direction {
    match s {
        "L" => Direction::Left,
        "R" => Direction::Right,
        "U" => Direction::Up,
        "D" => Direction::Down,
        _ => unreachable!(),
    }
}

fn parse_step1(s: &str) -> Vec<(Direction, IntType)> {
    s.lines()
        .map(|l| l.split_whitespace())
        .map(|mut values| {
            let dir = values.next().map(parse_dir).unwrap();
            let dist = values
                .next()
                .map(|s| s.parse::<IntType>().unwrap())
                .unwrap();

            (dir, dist)
        })
        .collect::<Vec<_>>()
}

pub fn step1(s: &str) -> Answer {
    let instructions = parse_step1(s);
    let path = create_vertices(&instructions);
    pick_area(&path).into()
}

fn parse_hex_dir(s: &str) -> Direction {
    match s {
        "0" => Direction::Right,
        "1" => Direction::Down,
        "2" => Direction::Left,
        "3" => Direction::Up,
        _ => unreachable!(),
    }
}

fn parse_step2(s: &str) -> Vec<(Direction, IntType)> {
    s.lines()
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .map(|s| &s[2..8])
        .map(|s| (&s[..5], &s[5..]))
        .map(|(distance, dir)| {
            let dir = parse_hex_dir(dir);
            let dist = IntType::from_str_radix(distance, 16).unwrap();
            (dir, dist)
        })
        .collect::<Vec<_>>()
}

pub fn step2(s: &str) -> Answer {
    let instructions = parse_step2(s);
    let path = create_vertices(&instructions);
    pick_area(&path).into()
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = r#"R 6 (#70c710)
D 5 (#0dc571)
L 2 (#5713f0)
D 2 (#d2c081)
R 2 (#59c680)
D 2 (#411b91)
L 5 (#8ceee2)
U 2 (#caa173)
L 1 (#1b58a2)
U 2 (#caa171)
R 2 (#7807d2)
U 3 (#a77fa3)
L 2 (#015232)
U 2 (#7a21e3)"#;

    #[test]
    fn parse_extracts_correct_number_of_lines() {
        assert_eq!(parse_step1(INPUT).len(), 14);
    }

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(62));
    }

    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Unsigned(952408144115));
    }
}

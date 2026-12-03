use common::{Answer, BooleanGrid, Coordinates};

type IntType = i16;
type Grid = BooleanGrid<IntType>;
type Coords = Coordinates<IntType>;

fn parse(s: &str) -> Grid {
    let mut map = Grid::new();
    s.lines().enumerate().for_each(|(y, l)| {
        l.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                map.mark((x, y).into())
            }
        })
    });
    map
}

fn calculate_squares(grid: &Grid, filter: fn(Coords, Coords) -> bool) -> usize {
    grid.iter()
        .map(|corner| {
            grid.iter()
                .filter(|point| filter(*corner, **point))
                .map(|point| {
                    let vector = *point - *corner;
                    (
                        Coords::new(corner.x() - vector.y(), corner.y() + vector.x()),
                        Coords::new(point.x() - vector.y(), point.y() + vector.x()),
                    )
                })
                .filter(|(p0, p1)| grid.contains(p0) && grid.contains(p1))
                .count()
        })
        .sum::<usize>()
        .into()
}

pub fn step1(s: &str) -> Answer {
    let grid = parse(s);

    calculate_squares(&grid, |corner, point| {
        point.y() == corner.y() && point.x() > corner.x()
    })
    .into()
}

pub fn step2(s: &str) -> Answer {
    let grid = parse(s);

    calculate_squares(&grid, |corner, point| {
        point != corner && point.y() >= corner.y() && point.x() > corner.x()
    })
    .into()
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;

    #[test]
    fn parse_extracts_correct_number_of_points() {
        assert_eq!(parse(INPUT).len(), 16);
    }

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(1));
    }

    #[test]
    fn step1_recognizes_two_squares() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(step1(input), Answer::Unsigned(2));
    }

    #[test]
    fn step1_recognizes_five_squares() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(step1(input), Answer::Unsigned(5));
    }

    #[test]
    fn step1_recognizes_thirthy_squares() {
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(step1(input), Answer::Unsigned(30));
    }

    #[test]
    fn step2_recognizes_six_straight_squares() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(step2(input), Answer::Unsigned(6));
    }

    #[test]
    fn step2_recognizes_six_rotated_squares() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(step2(input), Answer::Unsigned(6));
    }

    #[test]
    fn step2_recognizes_five_rotated_squares() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(step2(input), Answer::Unsigned(5));
    }

    #[test]
    fn step2_recognizes_only_squares() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(step2(input), Answer::Unsigned(196));
    }
}

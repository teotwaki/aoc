use common::{Answer, Coordinates, Direction, Grid};
use rustc_hash::FxHashSet;
use std::{cmp::Ordering, collections::BinaryHeap};

type IntType = i16;
type Map = Grid<IntType, i8>;
type Coords = Coordinates<IntType>;

fn parse(s: &str) -> Map {
    let mut map = Map::new();

    s.lines().enumerate().for_each(|(y, l)| {
        l.chars().enumerate().for_each(|(x, c)| {
            let value = c.to_digit(10).unwrap() as i8;
            map.store((x, y).into(), value);
        })
    });

    map
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Node {
    pos: Coords,
    cost: usize,
    direction: Direction,
    straight_steps: usize,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Node {
    fn new(pos: Coords, dir: Direction, map: &Map) -> Self {
        Self {
            pos,
            cost: *map.get(&pos).unwrap() as usize,
            direction: dir,
            straight_steps: 0,
        }
    }

    fn next(&self, map: &Map, dir: Direction, min_steps: usize, max_steps: usize) -> Option<Self> {
        let next = self.pos.next(dir);

        let is_turn = self.direction.is_vertical()
            && (dir == Direction::Left || dir == Direction::Right)
            || self.direction.is_horizontal() && (dir == Direction::Up || dir == Direction::Down);

        if self.direction == dir.opposite()
            || (is_turn && self.straight_steps < min_steps)
            || self.direction == dir && self.straight_steps == max_steps
            || !map.within_bounds(next)
        {
            None
        } else {
            let straight_steps = if self.direction == dir {
                self.straight_steps + 1
            } else {
                1
            };

            Some(Self {
                pos: next,
                cost: self.cost + *map.get(&next).unwrap() as usize,
                direction: dir,
                straight_steps,
            })
        }
    }

    fn neighbors(&self, map: &Map, min_steps: usize, max_steps: usize) -> Vec<Self> {
        [
            self.next(map, Direction::Left, min_steps, max_steps),
            self.next(map, Direction::Right, min_steps, max_steps),
            self.next(map, Direction::Up, min_steps, max_steps),
            self.next(map, Direction::Down, min_steps, max_steps),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn hashable(&self) -> (Coords, Direction, usize) {
        (self.pos, self.direction, self.straight_steps)
    }
}

fn cheapest_route_cost(map: &Map, min_steps: usize, max_steps: usize) -> Option<usize> {
    let target: Coords = (map.width() - 1, map.height() - 1).into();

    let mut heap = BinaryHeap::new();
    heap.push(Node::new((0, 1).into(), Direction::Down, map));
    heap.push(Node::new((1, 0).into(), Direction::Right, map));
    let mut seen = FxHashSet::default();

    while let Some(node) = heap.pop() {
        if !seen.insert(node.hashable()) {
            continue;
        }

        if node.pos == target && node.straight_steps >= min_steps {
            return Some(node.cost);
        } else {
            node.neighbors(map, min_steps, max_steps)
                .into_iter()
                .for_each(|n| heap.push(n));
        }
    }

    None
}

pub fn step1(s: &str) -> Answer {
    let map = parse(s);

    cheapest_route_cost(&map, 1, 3).unwrap_or(0).into()
}

pub fn step2(s: &str) -> Answer {
    let map = parse(s);

    cheapest_route_cost(&map, 4, 10).unwrap_or(0).into()
}

#[cfg(test)]
mod test_2023_17 {
    use super::*;

    const INPUT: &str = r#"2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533"#;

    #[test]
    fn parse_extracts_correct_number_of_lines() {
        assert_eq!(parse(INPUT).len(), 13 * 13);
    }

    #[test]
    fn parse_creates_map_correctly() {
        let map = parse(INPUT);
        assert_eq!(map.get(&(0, 0).into()), Some(2).as_ref());
        assert_eq!(map.get(&(12, 12).into()), Some(3).as_ref());
    }

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(102));
    }

    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Unsigned(94));
    }
}

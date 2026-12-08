use common::{Answer, Coordinates};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::collections::VecDeque;

type IntType = i16;
type Coords = Coordinates<IntType>;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct NodeId<'a>(&'a str);

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Instruction<'a> {
    At(NodeId<'a>, Coords),
    Between(NodeId<'a>, NodeId<'a>, NodeId<'a>),
    From(NodeId<'a>, Coords, NodeId<'a>),
}

impl<'a> From<&'a str> for Instruction<'a> {
    fn from(s: &'a str) -> Self {
        match s {
            s if s.contains("is at") => {
                let (name, coords) = s.split_once(" is at ").unwrap();
                let coords = Coords::try_from(coords).unwrap();

                Instruction::At(NodeId(name), coords)
            }
            s if s.contains("is between") => {
                let (name, others) = s.split_once(" is between ").unwrap();
                let (a, b) = others.split_once(" and ").unwrap();

                Instruction::Between(NodeId(name), NodeId(a), NodeId(b))
            }
            s if s.contains(" is ") => {
                let mut parts = s.split(" is ");
                let name = parts.next().unwrap();

                let mut parts = parts.next().unwrap().split(" from ");
                let coords = Coords::try_from(parts.next().unwrap()).unwrap();
                let from = parts.next().unwrap();

                Instruction::From(NodeId(name), coords, NodeId(from))
            }
            _ => unreachable!(),
        }
    }
}

fn parse(s: &str) -> Vec<Instruction<'_>> {
    s.lines().map(Instruction::from).collect()
}

fn filter_dependencies<'a>(
    instructions: &[Instruction<'a>],
    start: NodeId<'a>,
) -> VecDeque<Instruction<'a>> {
    let mut filtered = VecDeque::new();
    let mut q = VecDeque::from([start]);
    let mut visited = HashSet::default();

    while let Some(name) = q.pop_front() {
        instructions
            .iter()
            .map(|i| match i {
                Instruction::At(n, _) => (vec![n], i),
                Instruction::Between(n, a, b) => (vec![n, a, b], i),
                Instruction::From(n, _, f) => (vec![n, f], i),
            })
            .filter(|(names, _)| names.contains(&&name))
            .for_each(|(names, instruction)| {
                if !filtered.contains(instruction) {
                    filtered.push_back(*instruction);
                }

                names
                    .iter()
                    .filter(|&&&n| visited.insert(n))
                    .for_each(|&&n| {
                        q.push_back(n);
                    });
            });
    }

    filtered
}

fn calculate_points<'a>(instructions: &VecDeque<Instruction<'a>>) -> HashMap<NodeId<'a>, Coords> {
    let mut points = HashMap::default();

    instructions
        .iter()
        .rev()
        .for_each(|instruction| match instruction {
            Instruction::At(name, coords) => {
                points.insert(*name, *coords);
            }
            Instruction::Between(name, a, b) => {
                let a = *points.get(a).unwrap();
                let b = *points.get(b).unwrap();
                let diff = b - a;
                let coords = a + (diff.x() / 2, diff.y() / 2).into();

                points.insert(*name, coords);
            }
            Instruction::From(name, coords, from) => {
                points.insert(*name, *coords + *points.get(from).unwrap());
            }
        });

    points
}

pub fn step1(s: &str) -> Answer {
    let instructions = parse(s);
    let shovel = NodeId("SHOVEL");
    let instructions = filter_dependencies(&instructions, shovel);

    let points = calculate_points(&instructions);

    points
        .get(&shovel)
        .map(|p| format!("{},{}", p.x(), p.y()))
        .unwrap()
        .into()
}

pub fn step2(_: &str) -> Answer {
    ().into()
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    #[test]
    fn parse_extracts_correct_number_of_lines() {
        assert_eq!(parse(INPUT).len(), 8);
    }

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Text("10185,13797".to_string()));
    }

    /*
    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Unsigned(5));
    }
    */
}

use common::{Answer, Coordinates};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::collections::{VecDeque, hash_map::Entry};

type IntType = i16;
type Coords = Coordinates<IntType>;

struct Graph {
    nodes: HashMap<IntType, Node>,
}

impl Graph {
    fn new() -> Self {
        Self {
            nodes: HashMap::default(),
        }
    }

    fn insert_vertex(&mut self, a: IntType, b: IntType) {
        self.nodes.entry(a).or_default().add_neighbor(b);
        self.nodes.entry(b).or_default().add_neighbor(a);
    }

    fn len(&self) -> usize {
        self.nodes.len()
    }

    fn remove_node(&mut self, id: IntType) {
        if let Some(node) = self.nodes.remove(&id) {
            node.neighbors().for_each(|neighbor| {
                self.nodes.get_mut(&neighbor).unwrap().remove_neighbor(id);
            })
        }
    }

    fn prune_outer(&mut self) {
        let outer = self
            .nodes
            .iter()
            .filter(|(_, n)| n.len() < 4)
            .map(|(id, _)| *id)
            .collect::<Vec<_>>();

        outer.into_iter().for_each(|id| self.remove_node(id));
    }

    fn corners(&self) -> Vec<IntType> {
        self.nodes
            .iter()
            .filter(|(_, n)| n.len() == 2)
            .map(|(id, _)| *id)
            .collect()
    }

    fn bfs_distance(&self, start: IntType, target: IntType) -> Option<IntType> {
        let mut q = VecDeque::from([start]);
        let mut distances = HashMap::default();

        distances.insert(start, 0);

        while let Some(id) = q.pop_front() {
            let d = distances[&id];

            if id == target {
                return Some(d);
            }

            for n in self.nodes[&id].neighbors() {
                if let Entry::Vacant(e) = distances.entry(n) {
                    e.insert(d + 1);
                    q.push_back(n);
                }
            }
        }

        None
    }
}

#[derive(Debug, Clone, Default)]
struct Node {
    neighbors: HashSet<IntType>,
}

impl Node {
    fn add_neighbor(&mut self, id: IntType) {
        self.neighbors.insert(id);
    }

    fn remove_neighbor(&mut self, id: IntType) {
        self.neighbors.remove(&id);
    }

    fn len(&self) -> usize {
        self.neighbors.len()
    }

    fn neighbors(&self) -> impl Iterator<Item = IntType> {
        self.neighbors.iter().copied()
    }
}

fn parse(s: &str) -> Graph {
    let mut graph = Graph::new();

    s.lines().for_each(|l| {
        let mut parts = l.split("-");

        let id = parts.next().unwrap().parse::<IntType>().unwrap();
        parts
            .next()
            .unwrap()
            .split(",")
            .map(|s| s.parse().unwrap())
            .for_each(|neighbor| graph.insert_vertex(id, neighbor));
    });

    graph
}

pub fn step1(s: &str) -> Answer {
    let mut graph = parse(s);

    while graph.len() > 1 {
        graph.prune_outer();
    }

    graph.nodes.iter().next().map(|(id, _)| *id).unwrap().into()
}

fn is_top_left(corner: IntType, graph: &Graph, known_coords: &[(IntType, Coords)]) -> bool {
    let distances = known_coords
        .iter()
        .map(|&(id, coords)| coords.x() + coords.y() - graph.bfs_distance(corner, id).unwrap())
        .collect::<Vec<_>>();

    distances.iter().all(|&d| d == distances[0])
}

fn is_top_right(corner: IntType, graph: &Graph, known_coords: &[(IntType, Coords)]) -> bool {
    let distances = known_coords
        .iter()
        .map(|&(id, coords)| coords.x() - coords.y() + graph.bfs_distance(corner, id).unwrap())
        .collect::<Vec<_>>();

    distances.iter().all(|&d| d == distances[0])
}

fn calculate_offset(
    graph: &Graph,
    top_left_corner: IntType,
    top_right_corner: IntType,
    square_size: IntType,
    id: IntType,
) -> Coords {
    let top_left_dist = graph.bfs_distance(top_left_corner, id).unwrap();
    let top_right_dist = graph.bfs_distance(top_right_corner, id).unwrap();

    let x = (top_left_dist - top_right_dist + square_size) / 2;

    (x, top_left_dist - x).into()
}

pub fn step2(s: &str) -> Answer {
    let graph = parse(s);
    let corners = graph.corners();
    let square_size = graph.len().isqrt() as IntType;

    let known_coords = [
        (1, Coords::new(47, 30)),
        (2, Coords::new(29, 59)),
        (3, Coords::new(56, 35)),
    ];

    let top_left_corner = *corners
        .iter()
        .find(|&&id| is_top_left(id, &graph, &known_coords))
        .unwrap();

    let top_right_corner = *corners
        .iter()
        .find(|&&id| is_top_right(id, &graph, &known_coords))
        .unwrap();

    let offset = calculate_offset(&graph, top_left_corner, top_right_corner, square_size, 1);
    let root = known_coords[0].1 - offset;

    let target =
        calculate_offset(&graph, top_left_corner, top_right_corner, square_size, 2026) + root;

    format!("{},{}", target.x(), target.y()).into()
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    #[test]
    fn parse_extracts_correct_number_of_lines() {
        assert_eq!(parse(INPUT).nodes.len(), 9);
    }

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(6));
    }
}

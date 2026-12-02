use common::Answer;

#[cfg(feature = "ordered")]
use std::cmp::Ordering;

#[cfg(not(feature = "ordered"))]
use rustc_hash::FxHashMap as HashMap;

fn parse(s: &str) -> Vec<u8> {
    s.trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        })
        .collect()
}

fn distance(mut from: u8, mut to: u8) -> usize {
    from += 1;

    if to < from {
        to += 6;
    }

    (1 + (to - from)) as usize
}

pub fn step1(s: &str) -> Answer {
    let program = parse(s);

    let mut total_distance = 0;
    let mut current = 0;

    for next in program {
        total_distance += distance(current, next) as u16;
        current = next;
    }

    total_distance.into()
}

#[cfg(not(feature = "ordered"))]
fn find_furthest(from: u8, keys: Vec<u8>) -> Option<(u8, usize)> {
    keys.iter()
        .map(|k| (*k, distance(from, *k)))
        .max_by_key(|n| n.1)
}

#[cfg(not(feature = "ordered"))]
pub fn step2(s: &str) -> Answer {
    let mut hash: HashMap<u8, usize> = HashMap::default();
    parse(s)
        .into_iter()
        .for_each(|wp| *hash.entry(wp).or_default() += 1);

    let mut current: u8 = 0;
    let mut total_distance = 0;

    loop {
        if let Some((furthest, distance)) = find_furthest(current, hash.keys().copied().collect()) {
            let count = hash.get_mut(&furthest).unwrap();
            total_distance += distance;
            current = furthest;

            if *count == 1 {
                hash.remove(&furthest);
                if hash.is_empty() {
                    break;
                }
            } else {
                *count -= 1;
            }
        }
    }

    total_distance.into()
}

#[cfg(feature = "ordered")]
pub fn step2(s: &str) -> Answer {
    let mut waypoints = parse(s);

    waypoints.sort_by(|a, b| {
        if a == b {
            Ordering::Equal
        } else if a == &0 {
            Ordering::Less
        } else if b == &0 {
            Ordering::Greater
        } else {
            b.cmp(a)
        }
    });

    let mut total_distance = 0;
    let mut current: u8 = 0;

    for wp in waypoints {
        total_distance += distance(current, wp);
        current = wp;
    }

    total_distance.into()
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input = {"obbvb", "roygbv", "vbgyor", "vvvvvv"}, distance = {16, 11, 30, 35})]
    fn step1_computes_expected_sample_result(input: &str, distance: u64) {
        assert_eq!(step1(input), Answer::Unsigned(distance));
    }

    #[parameterized(input = {"rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"}, distance = {32, 33, 55, 103})]
    fn step2_computes_expected_sample_result(input: &str, distance: u64) {
        assert_eq!(step2(input), Answer::Unsigned(distance));
    }
}

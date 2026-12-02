use common::Answer;
use rustc_hash::FxHashMap as HashMap;
use std::cmp::Ordering;

type IntType = u32;
type F = fn(&(IntType, usize), &(IntType, usize)) -> Ordering;

fn parse(s: &str) -> Vec<(IntType, usize)> {
    let mut hash: HashMap<IntType, usize> = HashMap::default();

    s.lines()
        .map(|l| l.parse::<IntType>().unwrap())
        .for_each(|i| *hash.entry(i).or_default() += 1);

    hash.into_iter().collect()
}

fn calculate(s: &str, f: F) -> Answer {
    let mut counts = parse(s);

    counts.sort_by(f);

    counts
        .into_iter()
        .take(3)
        .map(|(k, _)| k)
        .product::<IntType>()
        .into()
}

pub fn step1(s: &str) -> Answer {
    calculate(s, |a, b| b.1.cmp(&a.1))
}

pub fn step2(s: &str) -> Answer {
    calculate(s, |a, b| a.1.cmp(&b.1))
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(186276));
    }

    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Unsigned(193050));
    }
}

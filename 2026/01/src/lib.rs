use common::Answer;
use std::collections::HashMap;

type IntType = u32;

fn parse(s: &str) -> Vec<(IntType, usize)> {
    let ids = s
        .lines()
        .map(|l| l.parse::<IntType>().unwrap())
        .collect::<Vec<_>>();

    let mut hash: HashMap<IntType, usize> = HashMap::new();

    for i in ids {
        *hash.entry(i).or_default() += 1;
    }

    hash.into_iter().collect()
}

fn calculate(s: &str, f: fn(&(IntType, usize), &(IntType, usize)) -> std::cmp::Ordering) -> Answer {
    let mut counts = parse(s);

    counts.sort_by(f);

    counts
        .iter()
        .take(3)
        .map(|(k, _)| *k)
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
    fn parse_extracts_correct_number_of_lines() {
        assert_eq!(parse(INPUT).len(), 21);
    }

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(186276));
    }

    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Unsigned(193050));
    }
}

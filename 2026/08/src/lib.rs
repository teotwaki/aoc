use common::Answer;

fn parse(s: &str) -> (&str, usize, usize) {
    let mut lines = s.lines();

    let (_, seed) = lines.next().and_then(|s| s.split_once(' ')).unwrap();

    let start = lines
        .next()
        .and_then(|s| s.split_whitespace().nth(2))
        .and_then(|s| s.parse().ok())
        .unwrap();

    let length = lines
        .next()
        .and_then(|s| s.split_whitespace().nth(2))
        .and_then(|s| s.parse().ok())
        .unwrap();

    (seed, start, length)
}

fn extend_password(seed: &str, total_length: usize) -> String {
    let mut password = seed.to_string();
    let mut pos = 0;
    let mut length = 1;

    while password.len() < total_length {
        password += &password[pos..pos + length]
            .chars()
            .rev()
            .collect::<String>();

        pos += 1;
        length += 1;
    }

    password
}

pub fn step1(s: &str) -> Answer {
    let (seed, start, length) = parse(s);

    let password = extend_password(seed, start + length);
    password[start - 1..start - 1 + length].to_string().into()
}

fn find_char(seed: &[char], mut at: usize) -> char {
    let len = seed.len();

    while at > len {
        let n = at - len;
        let depth = triangular_ceil_root(n);
        at = 2 * depth + depth * (depth - 1) / 2 - n;
    }

    seed[at - 1]
}

fn triangular_ceil_root(n: usize) -> usize {
    let d = ((8 * n + 1).isqrt() - 1) / 2;
    if d * (d + 1) / 2 < n { d + 1 } else { d }
}

fn extend(seed: &str, offset: usize, length: usize) -> String {
    let chars = seed.chars().collect::<Vec<_>>();
    (offset..offset + length)
        .map(|at| find_char(&chars, at))
        .collect()
}

pub fn step2(s: &str) -> Answer {
    let (seed, start, length) = parse(s);
    let extra_security = 100_000_000_000_000;
    let start = extra_security + start;

    extend(seed, start, length).into()
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = r#"Seed: abcde
Password start: 60
Password length: 8"#;

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Text("dceacbed".to_string()));
    }

    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Text("edebcaac".to_string()));
    }
}

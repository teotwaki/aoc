use common::Answer;

fn calculate_min_instructions(barcode: &str) -> usize {
    'outer: for len in 1..=barcode.len() {
        for pos in 0..len {
            let mut chars = barcode[pos..].chars().step_by(len).filter(|&c| c != '?');

            if let Some(first) = chars.next()
                && chars.any(|c| c != first)
            {
                continue 'outer;
            }
        }
        return len;
    }

    unreachable!();
}

pub fn step1(s: &str) -> Answer {
    s.lines()
        .map(calculate_min_instructions)
        .sum::<usize>()
        .into()
}

pub fn step2(s: &str) -> Answer {
    calculate_min_instructions(s.replace("\n", "").as_str()).into()
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;

    #[test]
    fn step1_computes_expected_sample_result() {
        let input = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

        assert_eq!(step1(input), Answer::Unsigned(16));
    }

    #[parameterized(
        input = {
            "rgbrgbrgbr", "?rv", "o??v???y", "??bg?v??", "??b?????", "???"
        },
        expected = {
            3, 2, 5, 4, 1, 1
        }
    )]
    fn calculate_min_instructions_computes_correct_test_values(input: &str, expected: usize) {
        assert_eq!(calculate_min_instructions(input), expected);
    }

    #[test]
    fn calculate_min_instructions_handles_long_input() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(calculate_min_instructions(input), 16);
    }
}

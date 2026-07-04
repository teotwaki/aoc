use crate::Coordinates;
use memoize::memoize;
use num_traits::{Signed, ToPrimitive};
use std::iter::{Sum, successors};

pub fn number_length(n: u64) -> usize {
    (n as f64).log10().floor() as usize + 1
}

pub fn number_length_binary(n: u64) -> usize {
    64 - n.leading_zeros() as usize
}

pub fn number_length_u128(n: u128) -> usize {
    (n as f64).log10().floor() as usize + 1
}

pub fn number_length_successors(n: u64) -> usize {
    successors(Some(n), |&n| (n >= 10).then_some(n / 10)).count()
}

pub fn concat_numbers(a: u64, b: u64) -> u64 {
    a * 10u64.pow(number_length(b) as u32) + b
}

pub fn concat_numbers_checked(a: u64, b: u64) -> Option<u64> {
    a.checked_mul(10u64.pow(number_length(b) as u32))
        .and_then(|a| a.checked_add(b))
}

pub fn concat_numbers_u128(a: u128, b: u128) -> u128 {
    a * 10u128.pow(number_length_u128(b) as u32) + b
}

pub fn concat_numbers_u128_checked(a: u128, b: u128) -> Option<u128> {
    a.checked_mul(10u128.pow(number_length_u128(b) as u32))
        .and_then(|a| a.checked_add(b))
}

#[memoize]
pub fn factors(n: u64) -> Vec<u64> {
    let mut factors = vec![1, n];

    let mut i = 2;

    while i * i <= n {
        if n.is_multiple_of(i) {
            factors.push(i);

            if i * i != n {
                factors.push(n / i);
            }
        }

        i += 1;
    }

    factors.sort();
    factors.dedup();

    factors
}

// Shoelace formula, aka Gauss' area formula
pub fn area<T>(points: &[Coordinates<T>]) -> T
where
    T: Signed + ToPrimitive + Copy + Sum,
{
    points
        .windows(2)
        .map(|w| w[0].x() * w[1].y() - w[1].x() * w[0].y())
        .sum::<T>()
        .abs()
        / (T::one() + T::one())
}

pub fn perimeter<T>(path: &[Coordinates<T>]) -> T
where
    T: Signed + Copy + Sum,
{
    path.windows(2)
        .map(|w| (w[1].x() - w[0].x()).abs() + (w[1].y() - w[0].y()).abs())
        .sum()
}

// Pick's theorem (interior lattice points)
pub fn pick_area<T>(path: &[Coordinates<T>]) -> usize
where
    T: Signed + ToPrimitive + Copy + Sum,
{
    area(path).to_usize().unwrap() + perimeter(path).to_usize().unwrap() / 2 + 1
}

pub fn interior_area<T>(path: &[Coordinates<T>]) -> usize
where
    T: Signed + ToPrimitive + Copy + Sum,
{
    area(path).to_usize().unwrap() - perimeter(path).to_usize().unwrap() / 2 + 1
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(
        input = { 0, 1, 2, 3, 4, 15, 16, 255, 256, u64::MAX },
        result = { 0, 1, 2, 2, 3, 4, 5, 8, 9, 64 }
    )]
    fn number_length_binary_finds_correct_length(input: u64, result: usize) {
        assert_eq!(number_length_binary(input), result);
    }

    #[parameterized(
        input = { 1, 6, 28, 49, 100 },
        result = { vec![1], vec![1, 2, 3, 6], vec![1, 2, 4, 7, 14, 28], vec![1, 7, 49], vec![1, 2, 4, 5, 10, 20, 25, 50, 100] }
    )]
    fn factors_finds_correct_factors(input: u64, result: Vec<u64>) {
        assert_eq!(factors(input), result);
    }

    #[parameterized(
        input = {0, 1_000, 1_000_000_000, 10_000_000_000_000_000_000, u64::MAX },
        result = { 1, 4, 10, 20, 20 }
    )]
    fn number_length_finds_correct_length(input: u64, result: usize) {
        assert_eq!(number_length(input), result);
    }

    #[parameterized(
        input = {0, 1_000, 1_000_000_000, 10_000_000_000_000_000_000, u64::MAX },
        result = { 1, 4, 10, 20, 20 }
    )]
    fn number_length_successors_finds_correct_length(input: u64, result: usize) {
        assert_eq!(number_length_successors(input), result);
    }

    #[test]
    fn number_length_u128_handles_max_length() {
        assert_eq!(number_length_u128(u128::MAX), 39);
    }
}

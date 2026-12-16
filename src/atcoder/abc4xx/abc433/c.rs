// https://atcoder.jp/contests/abc433/tasks/abc433_c

use std::cmp::min;
use itertools::Itertools;

fn run(s: &str) -> usize {
    s.chars()
        .dedup_with_count()
        .tuple_windows()
        .filter_map(|(a, b)| {
            let x = a.1 as usize;
            let y = b.1 as usize;

            (x + 1 == y).then_some(min(a.0, b.0))
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(&'static str, usize);

    #[test]
    fn abc433_b() {
        let tests = [
            TestCase("1122", 2),
            TestCase("7788788", 3),
            TestCase("2025", 0),
            TestCase("1112222334445556555", 11),
        ];

        for TestCase(s, expected) in tests {
            assert_eq!(run(s), expected);
        }
    }
}

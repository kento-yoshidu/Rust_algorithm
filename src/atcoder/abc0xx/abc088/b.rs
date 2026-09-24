// https://atcoder.jp/contests/abc088/tasks/abc088_b

use itertools::Itertools;

fn run(_n: usize, a: Vec<isize>) -> isize {
    a.into_iter()
        .sorted()
        .rev()
        .enumerate()
        .map(|(i, num)| {
            if i % 2 == 0 {
                num
            } else {
                -num
            }
        }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<isize>, isize);

    #[test]
    fn abc088_b() {
        let tests = [
            TestCase(2, vec![3, 1], 2),
            TestCase(2, vec![2, 7, 4], 5),
            TestCase(2, vec![20, 18, 2, 18], 18),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

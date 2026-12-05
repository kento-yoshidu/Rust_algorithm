// https://atcoder.jp/contests/awc0052/tasks/awc0052_a

use std::cmp::max;

fn run(_n: usize, a: Vec<isize>) -> usize {
    a.windows(2)
        .fold((1, 1), |(state, m), arr| {
            if arr[1] > arr[0] {
                (state + 1, max(m, state + 1))
            } else {
                (1, m)
            }
        })
        .1
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<isize>, usize);

    #[test]
    fn awc0051_a() {
        let tests = [
            TestCase(7, vec![20, 22, 21, 23, 25, 27, 24], 4),
            TestCase(12, vec![15, 18, 20, 19, 17, 18, 19, 20, 21, 22, 20, 21], 6),
            TestCase(20, vec![-5, -3, 0, 2, 5, 8, 12, 15, 14, 13, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20], 10),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

// https://atcoder.jp/contests/awc0001/tasks/awc0001_d

use std::cmp::max;

fn run(n: usize, m: usize, k: usize, ab: Vec<(usize, usize)>) -> usize {
    let mut dp = vec![vec![0; m+1]; n+1];

    for i in 1..=n {
        let (a, b) = ab[i-1];

        dp[i][b] = dp[i][b].max(a);

        let lo = i.saturating_sub(k).max(1);

        for prev in lo..=i-1 {
            for c in b..=m {
                if dp[prev][c-b] > 0 {
                    dp[i][c] = max(dp[i][c], dp[prev][c-b] + a);
                }
            }
        }
    }

    *dp.iter()
        .map(|v| v.iter().max().unwrap())
        .max()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, usize, Vec<(usize, usize)>, usize);

    #[test]
    fn awc0001_d() {
        let tests = [
            TestCase(5, 10, 2, vec![(8, 3), (5, 4), (10, 5), (3, 2), (7, 3)], 21),
            TestCase(4, 5, 1, vec![(100, 2), (200, 3), (150, 2), (50, 1)], 350),
            TestCase(10, 50, 3, vec![(1000000000, 10), (500000000, 8), (800000000, 12), (300000000, 5), (600000000, 15), (900000000, 20), (400000000, 7), (700000000, 11), (200000000, 6), (550000000, 9)], 3450000000),
        ];

        for TestCase(n, m, k, ab, expected) in tests {
            assert_eq!(run(n, m, k, ab), expected);
        }
    }
}

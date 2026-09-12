// https://atcoder.jp/contests/abc367/tasks/abc367_c

use itertools::Itertools;

fn run(_n: usize, k: usize, r: Vec<usize>) -> Vec<Vec<usize>> {
    let ranges: Vec<Vec<usize>> = r.iter()
        .map(|&ri| (1..=ri).collect())
        .collect();

    let mut ans = Vec::new();

    for combo in ranges.into_iter().multi_cartesian_product() {
        if combo.iter().sum::<usize>() % k == 0 {
                ans.push(combo);
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, Vec<Vec<usize>>);

    #[test]
    fn abc367_c() {
        let tests = [
            TestCase(3, 2, vec![2, 1, 3], vec![vec![1, 1, 2], vec![2, 1, 1], vec![2, 1, 3]]),
            TestCase(1, 2, vec![1], vec![]),
            TestCase(5, 5, vec![2, 3, 2, 3, 2], vec![vec![1, 1, 1, 1, 1], vec![1, 2, 2, 3, 2], vec![1, 3, 1, 3, 2], vec![1, 3, 2, 2, 2], vec![1, 3, 2, 3, 1], vec![2, 1, 2, 3, 2], vec![2, 2, 1, 3, 2], vec![2, 2, 2, 2, 2], vec![2, 2, 2, 3, 1], vec![2, 3, 1, 2, 2], vec![2, 3, 1, 3, 1], vec![2, 3, 2, 1, 2], vec![2, 3, 2, 2, 1]]),
        ];

        for TestCase(n, k, r, expected) in tests {
            assert_eq!(run(n, k, r), expected);
        }
    }
}

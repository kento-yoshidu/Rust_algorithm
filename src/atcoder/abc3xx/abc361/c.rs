// https://atcoder.jp/contests/abc361/tasks/abc361_c

use itertools::Itertools;

fn run(n: usize, k: usize, a: Vec<usize>) -> usize {
    let a: Vec<usize> = a.into_iter().sorted().collect();

    let mut ans = std::usize::MAX;

    for i in 0..=k {
        ans = ans.min(a[(n-k)+i-1] - a[i]);
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, usize);

    #[test]
    fn abc361_c() {
        let tests = [
            TestCase(5, 2, vec![3, 1, 5, 4, 9], 2),
            TestCase(6, 5, vec![1, 1, 1, 1, 1, 1], 0),
            TestCase(8, 3, vec![31, 43, 26, 6, 18, 36, 22, 13], 18),
        ];

        for TestCase(n, k, a, expected) in tests {
            assert_eq!(run(n, k, a), expected);
        }
    }
}

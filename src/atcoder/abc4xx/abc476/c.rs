// https://atcoder.jp/contests/abc476/tasks/abc476_c

use itertools::Itertools;

fn run(n: usize, a: Vec<usize>) -> Vec<usize> {
    let mut sorted: Vec<&usize> = a.iter().take(3).sorted().rev().collect();

    let mut ans = Vec::new();

    ans.push(*sorted[2]);

    for i in 3..n {
        sorted.push(&a[i]);
        sorted.sort();
        sorted.reverse();
        sorted.pop();

        ans.push(*sorted[2]);
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<usize>, Vec<usize>);

    #[test]
    fn abc476_c() {
        let tests = [
            TestCase(5, vec![1, 2, 1, 2, 3], vec![1, 1, 2]),
            TestCase(10, vec![1, 1, 1, 3, 2, 5, 4, 3, 6, 5], vec![1, 1, 1, 2, 3, 3, 4, 5]),
            TestCase(10, vec![11, 9, 1, 3, 17, 19, 10, 19, 17, 3], vec![1, 3, 9, 11, 11, 17, 17, 17]),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

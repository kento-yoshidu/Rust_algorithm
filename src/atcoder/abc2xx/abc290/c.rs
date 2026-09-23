// https://atcoder.jp/contests/abc290/tasks/abc290_c

use std::collections::HashSet;

fn run(_n: usize, k: usize, a: Vec<usize>) -> usize {
    let mut set = HashSet::new();

    for a in a {
        set.insert(a);
    }

    (0..k)
        .find(|i| set.get(i).is_none())
        .unwrap_or(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, usize);

    #[test]
    fn abc290_c() {
        let tests = [
            TestCase(7, 3, vec![2, 0, 2, 3, 2, 1, 9], 3),
        ];

        for TestCase(n, k, a, expected) in tests {
            assert_eq!(run(n, k, a), expected);
        }
    }
}

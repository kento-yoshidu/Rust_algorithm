// https://atcoder.jp/contests/abc289/tasks/abc289_c

use std::collections::HashSet;

fn run(n: usize, m: usize, ca: Vec<(usize, Vec<usize>)>) -> usize {
    let mut ans = 0;

    for bit in 0..(1 << m) {
        let mut set = HashSet::new();

        for i in 0..m {
            if bit & (1 << i) != 0 {
                let a = &ca[i].1;

                for a in a {
                    set.insert(a);
                }
            }
        }

        if (1..=n)
            .all(|i| {
                set.get(&i).is_some()
            }) {
                ans += 1;
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<(usize, Vec<usize>)>, usize);

    #[test]
    fn abc289_c() {
        let tests = [
            TestCase(3, 3, vec![(2, vec![1, 2]), (2, vec![1, 3]), (1, vec![2])], 3),
            TestCase(4, 2, vec![(2, vec![1, 2]), (2, vec![1, 3])], 0),
            TestCase(6, 6, vec![(3, vec![2, 3, 6]), (3, vec![2, 4, 6]), (2, vec![3, 6]), (3, vec![1, 5, 6]), (3, vec![1, 3, 6]), (2, vec![1, 4])], 18),
        ];

        for TestCase(n, m, ca, expected) in tests {
            assert_eq!(run(n, m, ca), expected);
        }
    }
}

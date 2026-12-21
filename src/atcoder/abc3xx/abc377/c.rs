// https://atcoder.jp/contests/abc377/tasks/abc377_c

use std::collections::HashSet;

fn run(n: usize, _m: usize, ab: Vec<(isize, isize)>) -> usize {
    let mut set = HashSet::new();

    let dis = vec![(2, 1), (1, 2), (-1, 2), (-2, 1), (-2, -1), (-1, -2), (1, -2), (2, -1)];

    for (a, b) in ab {
        set.insert((a, b));

        for i in 0..8 {
            if 1 <= a + dis[i].0 &&
               a + dis[i].0 <= n as isize &&
               1 <= b + dis[i].1 &&
               b + dis[i].1 <= n as isize {
                set.insert((a + dis[i].0, b + dis[i].1));
               }
            }
    }

    n * n - set.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<(isize, isize)>, usize);

    #[test]
    fn abc377_c() {
        let tests = [
            TestCase(8, 6, vec![(1, 4), (2, 1), (3, 8), (4, 5), (5, 2), (8, 3)], 38),
            TestCase(1000000000, 1, vec![(1, 1)], 999999999999999997),
            TestCase(20, 10, vec![(1, 4), (7, 11), (7, 15), (8, 10), (11, 6), (12, 5), (13, 1), (15, 2), (20, 10), (20, 15)], 338),
        ];

        for TestCase(n, m, ab, expected) in tests {
            assert_eq!(run(n, m, ab), expected);
        }
    }
}

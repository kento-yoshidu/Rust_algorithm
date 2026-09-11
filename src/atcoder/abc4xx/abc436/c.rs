// https://atcoder.jp/contests/abc436/tasks/abc436_c

use std::collections::HashSet;

pub fn run(_n: usize, _m: usize, rc: Vec<(usize, usize)>) -> usize {
    let mut set = HashSet::new();

    let mut ans = 0;

    for (r, c) in rc {
        let mut flag = true;

        for i in r-1..=r+1 {
            for j in c-1..=c+1 {
                if set.contains(&(i, j)) {
                    flag = false;
                }
            }
        }

        if flag {
            set.insert((r, c));
            ans += 1;
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<(usize, usize)>, usize);

    #[test]
    fn abc436_c() {
        let tests = [
            TestCase(4, 3, vec![(1, 1), (2, 2), (2, 3)], 2),
            TestCase(1000000000, 4, vec![(1, 1), (1, 101), (101, 1), (101 ,101)], 4),
            TestCase(8, 10, vec![(6, 5), (7, 3), (6, 7), (3, 4), (4, 2), (3, 7), (1, 3), (7, 4), (6, 1), (6, 1)], 8),
        ];

        for TestCase(n, m, rc, expected) in tests {
            assert_eq!(run(n, m, rc), expected);
        }
    }
}

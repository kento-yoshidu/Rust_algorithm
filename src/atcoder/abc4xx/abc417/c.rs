// https://atcoder.jp/contests/abc417/tasks/abc417_c

use std::collections::HashMap;

fn run(n: usize, a: Vec<isize>) -> usize {
    let mut map = HashMap::new();

    let mut ans = 0;

    for i in 0..n {
        let v = i as isize + a[i];

        *map.entry(v).or_insert(0) += 1;

        let target = i as isize - a[i];

        if let Some(count) = map.get(&target) {
            ans += count;
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<isize>, usize);

    #[test]
    fn abc417_c() {
        let tests = [
            TestCase(9, vec![3, 1, 4, 1, 5, 9, 2, 6, 5], 3),
            TestCase(3, vec![123456, 123456, 123456], 0),
            TestCase(30, vec![8, 3, 6, 4, 9, 6, 5, 6, 5, 6, 3, 4, 7, 3, 7, 4, 9, 8, 5, 8, 3, 6, 8, 8, 4, 5, 5, 5, 6, 5], 17),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

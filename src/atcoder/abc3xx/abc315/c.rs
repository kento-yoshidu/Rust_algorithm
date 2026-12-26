// https://atcoder.jp/contests/abc315/tasks/abc315_c

use std::collections::HashMap;
use std::cmp::max;
use itertools::Itertools;

fn run(n: usize, fs: Vec<(usize, usize)>) -> usize {
    let mut v = vec![0; n];

    for (f, s) in fs.iter() {
        v[*f-1] = v[*f-1].max(*s);
    }

    v.sort();
    v.reverse();

    let x = v[0] + v[1];

    let mut map = HashMap::new();

    for (f, s) in fs {
        map.entry(f).or_insert_with(Vec::new).push(s);
    }

    let y = map.into_iter()
        .filter(|(_, v)| {
            v.len() >= 2
        })
        .map(|(_, v)| {
            let arr: Vec<&usize> = v.iter().sorted().rev().collect();

            arr[0] + arr[1] / 2
        })
        .max()
        .unwrap_or(0);

    max(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<(usize, usize)>, usize);

    #[test]
    fn abc315_c() {
        let tests = [
            TestCase(4, vec![(1, 4), (2, 10), (2, 8), (3, 6)], 16),
            TestCase(4, vec![(4, 10), (3, 2), (2, 4), (4, 12)], 17),
        ];

        for TestCase(n, fs, expected) in tests {
            assert_eq!(run(n, fs), expected);
        }
    }
}

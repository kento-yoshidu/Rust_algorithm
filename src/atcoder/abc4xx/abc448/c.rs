// https://atcoder.jp/contests/abc448/tasks/abc448_c

use itertools::Itertools;

fn run(_n: usize, _q: usize, a: Vec<usize>, query: Vec<(usize, Vec<usize>)>) -> Vec<usize> {
    let a: Vec<(usize, usize)> = a.into_iter()
        .enumerate()
        .sorted_by(|(_, a), (_, b)| b.cmp(a))
        .map(|(i, a)| (i + 1, a))
        .rev()
        .collect();

    let mut ans = Vec::new();

    for (_, v) in query {
        for (i, num) in a.iter() {
            if !v.contains(&i) {
                ans.push(*num);
                break;
            }
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, Vec<(usize, Vec<usize>)>, Vec<usize>);

    #[test]
    fn abc448_b() {
        let tests = [
            TestCase(6, 6, vec![3, 2, 5, 9, 1, 2], vec![(2, vec![4, 5]), (5, vec![1, 2, 3, 4, 6]), (3, vec![2, 5, 6]), (4, vec![1, 2, 5, 6]), (1, vec![5]), (3, vec![1, 2, 3])], vec![2, 1, 3, 5, 2, 1]),
        ];

        for TestCase(n, q, a, query, expected) in tests {
            assert_eq!(run(n, q, a, query), expected);
        }
    }
}

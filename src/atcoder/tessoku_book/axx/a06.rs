// https://atcoder.jp/contests/tessoku-book/tasks/math_and_algorithm_ai

fn run(n: usize, _q: usize, a: &Vec<usize>, lr: Vec<(usize, usize)>) -> Vec<usize> {
    let mut acc = vec![0];

    for i in 0..n {
        acc.push(acc[i] + a[i]);
    }

    lr.into_iter()
        .map(|(l, r)| {
            acc[r] - acc[l-1]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, Vec<(usize, usize)>, Vec<usize>);

    #[test]
    fn tessoku_a06() {
        let tests = [
            TestCase(10, 5, vec![8, 6, 9, 1, 2, 1, 10, 100, 1000, 10000], vec![(2, 3), (1, 4), (3, 9), (6, 8), (1, 10)], vec![15, 24, 1123, 111, 11137]),
        ];

        for TestCase(n, q, a, l, expected) in tests {
            assert_eq!(run(n, q, &a, l), expected);
        }
    }
}

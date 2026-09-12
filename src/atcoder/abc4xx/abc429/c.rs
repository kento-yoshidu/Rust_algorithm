// https://atcoder.jp/contests/abc429/tasks/abc429_c

fn run(n: usize, a: Vec<usize>) -> usize {
    let mut v = vec![0; n];

    for a in a {
        v[a-1] += 1;
    }

    (0..n)
        .map(|i| {
            if v[i] < 2 {
                0
            } else {
                v[i] * (v[i]-1) * (n - v[i]) / 2
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<usize>, usize);

    #[test]
    fn abc429_c() {
        let tests = [
            TestCase(5, vec![3, 2, 5, 2, 2], 6),
            TestCase(3, vec![1, 1, 1], 0),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

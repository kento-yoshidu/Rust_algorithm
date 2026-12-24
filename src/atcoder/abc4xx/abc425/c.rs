// https://atcoder.jp/contests/abc425/tasks/abc425_c

fn run(n: usize, _q: usize, a: Vec<usize>, query: Vec<(usize, usize, Option<usize>)>) -> Vec<usize> {
    let mut cum_sum = vec![0];

    for i in 0..n {
        cum_sum.push(a[i] + cum_sum[i]);
    }

    let mut ans = Vec::new();
    let mut offset = 0;

    for (q, x, y) in query {
        match q {
            1 => {
                offset += x;
            },
            2 => {
                let y = y.unwrap();

                let start = (offset + x - 1) % n;
                let end = (offset + y - 1) % n;

                if start <= end {
                    ans.push(cum_sum[end + 1] - cum_sum[start]);
                } else {
                    let s = cum_sum[n] - cum_sum[start];
                    let e = cum_sum[end + 1] - cum_sum[0];

                    ans.push(s + e);
                }

            },
            _ => unreachable!(),
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, Vec<(usize, usize, Option<usize>)>, Vec<usize>);

    #[test]
    fn abc425_c() {
        let tests = [
            TestCase(4, 3, vec![3, 1, 4, 5], vec![(2, 1, Some(3)), (1, 1, None), (2, 2, Some(3))], vec![8, 9]),
            TestCase(5, 7, vec![1, 2, 4, 8, 16], vec![ (2, 1, Some(5)), (1, 4, None), (1, 5, None), (2, 1, Some(5)), (2, 2, Some(4)), (1, 1, None), (2, 3, Some(3))], vec![31, 31, 7, 4]),
        ];

        for TestCase(n, q, a, query, expected) in tests {
            assert_eq!(run(n, q, a, query), expected);
        }
    }
}

// https://atcoder.jp/contests/abc372/tasks/abc372_c

fn run(n: usize, _q: usize, s: &str, xc: Vec<(usize, char)>) -> Vec<usize> {
    let mut chars: Vec<char> = s.chars().collect();

    let mut count = chars.windows(3)
        .filter(|arr| {
            *arr == ['A', 'B', 'C']
        })
        .count();

    let mut ans = Vec::new();

    for (x, c) in xc {
        let x = x-1;

        for k in 0..3 {
            if x < k {
                continue;
            }

            let i = x - k;

            if i + 2 < n {
                if chars[i] == 'A' && chars[i+1] == 'B' && chars[i+2] == 'C' {
                    count -= 1;
                }
            }
        }

        chars[x] = c;

        for k in 0..3 {
            if x < k {
                continue;
            }

            let i = x - k;

            if i + 2 < n {
                if chars[i] == 'A' && chars[i+1] == 'B' && chars[i+2] == 'C' {
                    count += 1;
                }
            }
        }

        ans.push(count)
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, &'static str, Vec<(usize, char)>, Vec<usize>);

    #[test]
    fn abc372_c() {
        let tests = [
            TestCase(7, 4, "ABCDABC", vec![(4, 'B'), (3, 'A'), (5, 'C'), (4, 'G')], vec![2, 1, 1, 0]),
            TestCase(3, 3, "ABC", vec![(1, 'A'), (2, 'B'), (3, 'C')], vec![1, 1, 1]),
            TestCase(15, 10, "BBCCBCACCBACACA", vec![(9, 'C'), (11, 'B'), (5, 'B'), (11, 'B'), (4, 'A'), (8, 'C'), (8, 'B'), (5, 'B'), (7, 'B'), (14, 'B')], vec![0, 0, 0, 0, 1, 1, 2, 2, 1, 1]),
        ];

        for TestCase(n, q, s, xc, expected) in tests {
            assert_eq!(run(n, q, s, xc), expected);
        }
    }
}

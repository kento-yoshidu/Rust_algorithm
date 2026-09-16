// https://atcoder.jp/contests/abc368/tasks/abc368_c

fn run(_n: usize, h: Vec<isize>) -> isize {
    let mut ans = 0;

    for h in h {
        let mut h = h;

        loop {
            if ans % 3 == 0 || h <= 0 {
                break;
            }

            ans += 1;

            if ans % 3 == 0 {
                h -= 3;
            } else {
                h -= 1;
            }
        }

        if h > 0 {
            ans += 3 * (h / 5) + (h % 5).min(3);
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<isize>, isize);

    #[test]
    fn abc368_c() {
        let tests = [
            TestCase(3, vec![6, 2, 2], 8),
            TestCase(9, vec![1, 12, 123, 1234, 12345, 123456, 1234567, 12345678, 123456789], 82304529),
            TestCase(5, vec![1000000000, 1000000000, 1000000000, 1000000000, 1000000000], 3000000000),
        ];

        for TestCase(n, h, expected) in tests {
            assert_eq!(run(n, h), expected);
        }
    }
}

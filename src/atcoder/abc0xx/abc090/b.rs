// https://atcoder.jp/contests/abc090/tasks/abc090_b

fn calc(s: String) -> bool {
    s.chars().eq(s.chars().rev())
}

fn run(a: usize, b: usize) -> usize {
    (a..=b)
        .filter(|num| {
            calc(num.to_string())
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, usize);

    #[test]
    fn abc090_b() {
        let tests = [
            TestCase(11009, 11332, 4),
            TestCase(31415, 92653, 612),
        ];

        for TestCase(a, b, expected) in tests {
            assert_eq!(run(a, b), expected);
        }
    }
}

// https://atcoder.jp/contests/abc474/tasks/abc474_b

fn run(_n: usize, p: Vec<usize>) -> &'static str {
    for (i, p) in p.into_iter().enumerate() {
        if i / 10 != (p-1) / 10 {
            return "No";
        }
    }

    "Yes"
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<usize>, &'static str);

    #[test]
    fn abc473_a() {
        let tests = [
            TestCase(25, vec![1, 6, 5, 7, 8, 10, 2, 4, 3, 9, 15, 17, 12, 11, 19, 20, 18, 13, 14, 16, 21, 23, 24, 22, 25], "Yes"),
            TestCase(11, vec![11, 10, 7, 2, 1, 5, 6, 4, 8, 9, 3], "No"),
        ];

        for TestCase(n, p, expected) in tests {
            assert_eq!(run(n, p), expected);
        }
    }
}

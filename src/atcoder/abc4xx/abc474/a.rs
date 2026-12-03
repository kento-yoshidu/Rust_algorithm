// https://atcoder.jp/contests/abc474/tasks/abc474_a

fn run(x: usize) -> usize {
    match x {
        1 => x + 1,
        _ => x - 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize);

    #[test]
    fn abc474_a() {
        let tests = [
            TestCase(1, 2),
            TestCase(2, 1),
            TestCase(3, 2),
        ];

        for TestCase(x, expected) in tests {
            assert_eq!(run(x), expected);
        }
    }
}

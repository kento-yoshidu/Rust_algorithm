// https://atcoder.jp/contests/tessoku-book/tasks/tessoku_book_ae

fn run(n: usize) -> usize {
    let a = n / 3;
    let b = n / 5;
    let c = n / 15;

    a + b - c
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize);

    #[test]
    fn tessoku_a31() {
        let tests = [
            TestCase(10, 5),
            TestCase(30, 14),
            TestCase(100000000000, 46666666667),
        ];

        for TestCase(n, expected) in tests {
            assert_eq!(run(n), expected);
        }
    }
}

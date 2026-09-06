// https://atcoder.jp/contests/tessoku-book/tasks/tessoku_book_dd

fn run(n: usize) -> usize {
    let a = n / 3;
    let b = n / 5;
    let c = n / 7;

    let x = n / (3 * 5);
    let y = n / (3 * 7);
    let z = n / (5 * 7);

    let nn = n / (3 * 5 * 7);

    a + b + c - x - y - z + nn
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize);

    #[test]
    fn tessoku_a32() {
        let tests = [
            TestCase(10, 6),
            TestCase(210, 114),
            TestCase(100000000000, 54285714286),
        ];

        for TestCase(n, expected) in tests {
            assert_eq!(run(n), expected);
        }
    }
}

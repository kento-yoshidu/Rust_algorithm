// https://atcoder.jp/contests/abc078/tasks/abc078_b

fn run(x: usize, y: usize, z: usize) -> usize {
    (x - z) / (y + z)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, usize, usize);

    #[test]
    fn abc078_b() {
        let tests = [
            TestCase(13, 3, 1, 3),
            TestCase(12, 3, 1, 2),
            TestCase(100000, 1, 1, 49999),
            TestCase(64146, 123, 456, 110),
            TestCase(64145, 123, 456, 109),
        ];

        for TestCase(x, y, z, expected) in tests {
            assert_eq!(run(x, y, z), expected);
        }
    }
}

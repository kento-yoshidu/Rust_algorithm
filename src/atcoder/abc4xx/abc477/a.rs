// https://atcoder.jp/contests/abc477/tasks/abc477_a

fn run(c: char) -> char {
    match c {
        'B' => 'Y',
        'Y' => 'R',
        'R' => 'B',
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(char, char);

    #[test]
    fn abc477_a() {
        let tests = [
            TestCase('B', 'Y'),
            TestCase('R', 'B'),
            TestCase('Y', 'R'),
        ];

        for TestCase(c, expected) in tests {
            assert_eq!(run(c), expected);
        }
    }
}

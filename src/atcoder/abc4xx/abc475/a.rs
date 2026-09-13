// https://atcoder.jp/contests/abc475/tasks/abc475_a

fn run(s: &str) -> String {
    let len = s.len();

    s.chars()
        .enumerate()
        .map(|(i, c)| {
            if i + 1 == len {
                c.to_string()
            } else {
                format!("{c}o")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(&'static str, &'static str);

    #[test]
    fn abc475_a() {
        let tests = [
            TestCase("mtr", "motor"),
            TestCase("mnclr", "monocolor"),
            TestCase("oo", "ooo"),
        ];

        for TestCase(s, expected) in tests {
            assert_eq!(run(s), expected);
        }
    }
}

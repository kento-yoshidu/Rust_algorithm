// https://atcoder.jp/contests/abc476/tasks/abc476_b

fn run(_n: usize, s: &str, t: &str) -> &'static str {
    if s.chars()
        .zip(t.chars())
        .any(|(s, t)| {
            t != '*' && s != t
        }) {
        "No"
    } else {
        "Yes"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, &'static str, &'static str, &'static str);

    #[test]
    fn abc476_b() {
        let tests = [
            TestCase(8, "chokudai", "**o*u*ai", "Yes"),
            TestCase(5, "snuke", "snake", "No"),
            TestCase(5, "yiwiy", "*****", "Yes"),
        ];

        for TestCase(n, s, t, expected) in tests {
            assert_eq!(run(n, s, t), expected);
        }
    }
}

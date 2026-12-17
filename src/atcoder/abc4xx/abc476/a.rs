// https://atcoder.jp/contests/abc476/tasks/abc476_a

fn run(s: &str) -> String {
    if s.chars().last().unwrap() == 'e' {
        format!("{}r", s)
    } else {
        format!("{}er", s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(&'static str, &'static str);

    #[test]
    fn abc476_a() {
        let tests = [
            TestCase("live", "liver"),
            TestCase("femur", "femurer"),
            TestCase("chimpanzee", "chimpanzeer"),
        ];

        for TestCase(s, expected) in tests {
            assert_eq!(run(s), expected);
        }
    }
}

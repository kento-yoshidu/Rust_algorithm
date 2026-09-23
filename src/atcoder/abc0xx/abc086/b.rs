// https://atcoder.jp/contests/abc086/tasks/abc086_b

use num_integer::Roots;

fn run(a: &str, b: &str) -> &'static str {
    let num: isize = (a.to_string() + b).parse().unwrap();

    if num.sqrt().pow(2) == num {
        "Yes"
    }
    else {
        "No"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(&'static str, &'static str, &'static str);

    #[test]
    fn abc086_b() {
        let tests = [
            TestCase("1", "21", "Yes"),
            TestCase("100", "100", "No"),
            TestCase("12", "10", "No"),
        ];

        for TestCase(a, b, expected) in tests {
            assert_eq!(run(a, b), expected);
        }
    }
}

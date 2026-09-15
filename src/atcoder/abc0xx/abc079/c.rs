// https://atcoder.jp/contests/abc079/tasks/abc079_c

fn run(s: &str) -> String {
    let nums: Vec<isize> = s.chars().map(|c| c.to_digit(10).unwrap() as isize).collect();

    for bit in 0..(1 << 3) {
        let mut ans = Vec::new();
        let mut sum = nums[0];

        for i in 0..3 {
            if bit & (1 << i) != 0 {
                sum += nums[i+1];
                ans.push('+');
            } else {
                sum -= nums[i+1];
                ans.push('-');
            }
        }

        if sum == 7 {
            return format!("{}{}{}{}{}{}{}=7", nums[0], ans[0], nums[1], ans[1], nums[2], ans[2], nums[3]);
        }
    }

    unreachable!();
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(&'static str, &'static str);

    #[test]
    fn abc079_c() {
        let tests = [
            TestCase("1222", "1+2+2+2=7"),
            TestCase("0290", "0-2+9-0=7"),
            TestCase("3242", "3+2+4-2=7"),
        ];

        for TestCase(s, expected) in tests {
            assert_eq!(run(s), expected);
        }
    }
}

// https://atcoder.jp/contests/abc434/tasks/abc434_c

fn run(_t: usize, case: Vec<(usize, usize, Vec<(usize, usize, usize)>)>) -> Vec<&'static str> {
    let mut ans = Vec::new();

    'outer: for (_n, h, tlv) in case {
        let mut prev_t = 0;

        let mut prev_low = h;
        let mut prev_high = h;

        for (t, l, v) in tlv {
            prev_low = prev_low.saturating_sub(t - prev_t);
            prev_high = prev_high + (t - prev_t);

            if v < prev_low || prev_high < l {
                ans.push("No");
                continue 'outer;
            }

            prev_t = t;
            prev_low = prev_low.max(l);
            prev_high = prev_high.min(v);
        }

        ans.push("Yes");
    }

    ans
}


#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<(usize, usize, Vec<(usize, usize, usize)>)>, Vec<&'static str>);

    #[test]
    fn abc434_c() {
        let tests = [
            TestCase(3, vec![(2, 5, vec![(3, 1, 4), (8, 9, 11)]), (2, 6, vec![(1, 1, 4), (3, 5, 8)]), (10, 36, vec![(27, 37, 38), (30, 34, 54), (38, 20, 77), (45, 1, 36), (49, 38, 51), (52, 31, 58), (65, 43, 60), (71, 14, 42), (73, 36, 38), (85, 14, 29)])], vec!["Yes", "No", "Yes"]),
        ];

        for TestCase(t, case, expected) in tests {
            assert_eq!(run(t, case), expected);
        }
    }
}

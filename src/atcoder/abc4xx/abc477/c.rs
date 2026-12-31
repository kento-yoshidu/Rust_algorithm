// https://atcoder.jp/contests/abc477/tasks/abc477_c

fn run(_q: usize, s: &str, t: &str, query: Vec<(usize, usize)>) -> Vec<&'static str> {
    let s: Vec<char> = s.chars().collect();
    let t: Vec<char> = t.chars().collect();

    let t_len = t.len();

    let mut cum_sum = vec![0; s.len()+1];

    if s.len() >= t.len() {
        for i in 0..=(s.len() - t_len) {
            let mut flag = true;

            for j in 0..t.len() {
                if s[i+j] != t[j] {
                    flag = false;
                }
            }

            if flag {
                cum_sum[i+1] = cum_sum[i] + 1;
            } else {
                cum_sum[i+1] = cum_sum[i];
            }
        }
    }

    let mut ans = Vec::new();

    for (l, r) in query {
        if r - l + 1 < t_len {
            ans.push("No");
        } else {
            if cum_sum[l-1] < cum_sum[r + 1 - t_len] {
                ans.push("Yes");
            } else {
                ans.push("No");
            }
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, &'static str, &'static str, Vec<(usize, usize)>, Vec<&'static str>);

    #[test]
    fn abc477_c() {
        let tests = [
            TestCase(3, "abcdabc", "bc", vec![(2, 6), (3, 5), (3, 7)], vec!["Yes", "No", "Yes"]),
            TestCase(10, "bbbaaabbbaaaaaabbbab", "bbb", vec![(5, 16), (5, 6), (2, 16), (6, 7), (17, 19), (3, 7), (7, 16), (7, 20), (17, 19), (2, 6)], vec!["Yes", "No", "Yes", "No", "No", "No", "Yes", "Yes", "No", "No"]),
        ];

        for TestCase(q, s, t, query, expected) in tests {
            assert_eq!(run(q, s, t, query), expected);
        }
    }
}

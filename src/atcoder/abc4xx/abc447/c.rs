// https://atcoder.jp/contests/abc447/tasks/abc447_c

fn calc(str: &str) -> Vec<usize> {
    let mut v = Vec::new();
    let mut cnt = 0;

    for c in str.chars() {
        if c == 'A' {
            cnt += 1;
        } else {
            v.push(cnt);
            cnt = 0;
        }
    }

    v.push(cnt);

    v
}

fn run(s: &str, t: &str) -> isize {
    if !s.chars().filter(|c| *c != 'A').eq(t.chars().filter(|c| *c != 'A')) {
        return -1;
    }

    let x = calc(&s);
    let y = calc(&t);

    x.into_iter()
        .zip(y)
        .map(|(x, y)| {
            (x as isize - y as isize).abs()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(&'static str, &'static str, isize);

    #[test]
    fn abc447_c() {
        let tests = [
            TestCase("ABC", "BACA", 3),
            TestCase("ABC", "ARC", -1),
            TestCase("ABC", "ABC", 0),
            TestCase("AAAWAZAAAABAAAU", "AWAAZABAAAAAUA", 9),
        ];

        for TestCase(s, t, expected) in tests {
            assert_eq!(run(s, t), expected);
        }
    }
}

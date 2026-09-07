// https://atcoder.jp/contests/abc474/tasks/abc474_d

fn run(_n: usize, a: Vec<usize>, b: Vec<usize>) -> Option<Vec<usize>> {
    // (A_i - B_i) * W_i の総和を正にできるか。
    // A_i > B_i の項が一つでもあれば、その項を 10^18 にすれば
    // 負の項の合計(絶対値 < 10^5 * 10^9 = 10^14)を必ず上回る。
    // A_i > B_i の項が一つも無ければ、W_i >= 1 では総和を正にできない。
    if a.iter().zip(&b).all(|(a, b)| a <= b) {
        return None;
    }

    Some(
        a.iter()
            .zip(&b)
            .map(|(a, b)| if a > b { 1_000_000_000_000_000_000 } else { 1 })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<usize>, Vec<usize>, Option<Vec<usize>>);

    #[test]
    fn abc474_d() {
        let tests = [
            TestCase(3, vec![4, 7, 4], vec![5, 5, 5], Some(vec![1, 1_000_000_000_000_000_000, 1])),
            TestCase(3, vec![3, 3, 3], vec![4, 7, 4], None),
            TestCase(1, vec![2], vec![2], None),
        ];

        for TestCase(n, a, b, expected) in tests {
            assert_eq!(run(n, a, b), expected);
        }
    }
}

// https://atcoder.jp/contests/awc0051/tasks/awc0051_a

fn run(_n: usize, _m: usize, _k: usize, p: Vec<usize>, l: Vec<usize>, t: Vec<usize>) -> usize {
    let max = t.into_iter()
        .map(|i| l[i-1])
        .max()
        .unwrap();

    p.into_iter()
        .filter(|p| *p <= max)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, usize, Vec<usize>, Vec<usize>, Vec<usize>, usize);

    #[test]
    fn awc0051_a() {
        let tests = [
            TestCase(5, 3, 2, vec![3, 7, 2, 5, 4], vec![5, 3, 7], vec![1, 3], 21),
            TestCase(6, 4, 3, vec![10, 20, 30, 40, 50, 60], vec![25, 15, 45, 35], vec![2, 3, 4], 100),
            TestCase(10, 5, 2, vec![100, 200, 300, 400, 500, 600, 700, 800, 900, 1000], vec![150, 350, 550, 750, 950], vec![3, 5], 4500),
        ];

        for TestCase(n, m, k, p, l, t, expected) in tests {
            assert_eq!(run(n, m, k, p, l, t), expected);
        }
    }
}

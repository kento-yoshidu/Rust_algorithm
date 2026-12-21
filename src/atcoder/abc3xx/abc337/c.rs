// https://atcoder.jp/contests/abc337/tasks/abc337_c

fn run(n: usize, a: Vec<isize>) -> Vec<usize> {
    let mut next = vec![0; n+1];
    let mut head = 0;

    for (i, a) in a.iter().enumerate() {
        if *a == -1 {
            head = i+1;
        } else {
            next[*a as usize] = i+1;
        }
    }

    let mut current = head;

    let mut ans = Vec::new();

    for _ in 0..n {
        ans.push(current);
        current = next[current];
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<isize>, Vec<usize>);

    #[test]
    fn abc337_c() {
        let tests = [
            TestCase(6, vec![4, 1, -1, 5, 3, 2], vec![3, 5, 4, 1, 2, 6]),
            TestCase(10, vec![-1, 1, 2, 3, 4, 5, 6, 7, 8, 9], vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            TestCase(30, vec![3, 25, 20, 6, 18, 12, 26, 1, 29, -1, 21, 17, 23, 9, 8, 30, 10, 15, 22, 27, 4, 13, 5, 11, 16, 24, 28, 2, 19, 7], vec![10, 17, 12, 6, 4, 21, 11, 24, 26, 7, 30, 16, 25, 2, 28, 27, 20, 3, 1, 8, 15, 18, 5, 23, 13, 22, 19, 29, 9, 14]),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

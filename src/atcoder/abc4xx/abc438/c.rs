// https://atcoder.jp/contests/abc438/tasks/abc438_c

fn run(n: usize, a: Vec<usize>) -> usize {
    let mut stack = Vec::new();

    for i in 0..n {
        stack.push(a[i]);

        let len = stack.len();

        if len < 4 {
            continue;
        }

        if stack[len - 1] == stack[len - 2] &&
           stack[len - 2] == stack[len - 3] &&
           stack[len - 3] == stack[len - 4]
        {
            for _ in 0..4 {
                stack.pop();
            }
        }
    }

    stack.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<usize>, usize);

    #[test]
    fn abc438_c() {
        let tests = [
            TestCase(10, vec![1, 1, 1, 4, 4, 4, 4, 1, 2, 3], 2),
            TestCase(3, vec![2, 1, 3], 3),
            TestCase(13, vec![1, 1, 4, 4, 4, 1, 1, 1, 1, 4, 1, 4, 1], 5),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

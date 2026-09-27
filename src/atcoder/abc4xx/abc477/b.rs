// https://atcoder.jp/contests/abc477/tasks/abc477_b

fn run(n: usize, d: isize, x: Vec<isize>) -> (usize, Vec<usize>) {
    let mut ans = Vec::new();

    for i in 0..n {
        let mut flag = true;

        for j in 0..n {
            if i == j {
                continue;
            }

            if (x[i] - x[j]).abs() < d {
                flag = false;
            }
        }

        if flag {
            ans.push(i+1);
        }
    }

    (ans.len(), ans)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, isize, Vec<isize>, (usize, Vec<usize>));

    #[test]
    fn abc477_b() {
        let tests = [
            TestCase(3, 3, vec![1, 5, 7], (1, vec![1])),
            TestCase(3, 2, vec![1, 1, 1], (0, vec![])),
            TestCase(8, 3, vec![4, 77, 20, 26, 9, 26, 22, 40], (4, vec![1, 2, 5, 8])),
        ];

        for TestCase(n, d, x, expected) in tests {
            assert_eq!(run(n, d, x), expected);
        }
    }
}

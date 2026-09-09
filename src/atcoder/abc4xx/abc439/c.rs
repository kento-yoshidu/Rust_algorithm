// https://atcoder.jp/contests/abc439/tasks/abc439_c

use num_integer::Roots;

fn run(n: usize) -> (usize, Vec<usize>) {
    let mut count = vec![0; n + 1];

    for i in 1..=n.sqrt() {
        for j in i+1..n {
            if i*i + j*j > n {
                break;
            }

            count[i*i+j*j] += 1;
        }
    }

    let ans: Vec<usize> = count.into_iter()
        .enumerate()
        .filter(|(_, c)| *c == 1)
        .map(|(i, _)| i)
        .collect();

    (ans.len(), ans)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, (usize, Vec<usize>));

    #[test]
    fn abc439_c() {
        let tests = [
            TestCase(10, (2, vec![5, 10])),
            TestCase(1, (0, Vec::new())),
            TestCase(50, (14, vec![5, 10, 13, 17, 20, 25, 26, 29, 34, 37, 40, 41, 45, 50])),
        ];

        for TestCase(n, expected) in tests {
            assert_eq!(run(n), expected);
        }
    }
}

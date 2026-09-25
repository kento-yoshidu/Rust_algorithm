// https://atcoder.jp/contests/abc276/tasks/abc276_c

fn run(n: usize, p: Vec<usize>) -> Vec<usize> {
    let pos = p.windows(2)
        .rposition(|arr| arr[0] > arr[1])
        .unwrap();

    let mut p = p;

    let mut index = 0;

    for i in pos+1..n {
        if p[i] < p[pos] {
            index = i;
        }
    }

    p.swap(pos, index);

    p[pos + 1..].reverse();

    p
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<usize>, Vec<usize>);

    #[test]
    fn abc276_c() {
        let tests = [
            TestCase(3, vec![3, 1, 2], vec![2, 3, 1]),
            TestCase(10, vec![9, 8, 6, 5, 10, 3, 1, 2, 4, 7], vec![9, 8, 6, 5, 10, 2, 7, 4, 3, 1]),
        ];

        for TestCase(n, p, expected) in tests {
            assert_eq!(run(n, p), expected);
        }
    }
}

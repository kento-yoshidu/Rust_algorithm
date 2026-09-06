// https://atcoder.jp/contests/abc474/tasks/abc474_c

fn run(n: usize, _q: usize, p: Vec<usize>, a: Vec<usize>) -> Vec<usize> {
    let mut flag = vec![false; n];

    for i in a.iter() {
        flag[i-1] = true;
    }

    let mut pp = Vec::new();
    let mut used = vec![false; n];

    for v in a.iter().rev() {
        if !used[*v-1] {
            used[*v-1] = true;
            pp.push(v);
        }
    }

    pp.reverse();

    let mut ans = Vec::new();

    for i in p {
        if !flag[i-1] {
            ans.push(i);
        }
    }

    for p in pp {
        ans.push(*p);
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, Vec<usize>, Vec<usize>);

    #[test]
    fn abc474_c() {
        let tests = [
            TestCase(4, 2, vec![2, 4, 3, 1], vec![3, 2], vec![4, 1, 3, 2]),
            TestCase(3, 3, vec![1, 2, 3], vec![1, 1, 1], vec![2, 3, 1]),
            TestCase(2, 5, vec![2, 1], vec![1, 1, 2, 2, 1], vec![2, 1]),
        ];

        for TestCase(n, q, p, a, expected) in tests {
            assert_eq!(run(n, q, p, a), expected);
        }
    }
}

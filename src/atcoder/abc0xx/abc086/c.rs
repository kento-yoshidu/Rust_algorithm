// https://atcoder.jp/contests/abc086/tasks/arc089_a

fn run(_n: usize, t: Vec<Vec<isize>>) -> &'static str {
    let mut pos = (0, 0);
    let mut time = 0;

    for a in t {
        // 今回移動できる時間
        let time_dif = a[0] - time;

        time = a[0];

        // どれだけのマス移動することになるか
        let dist = (pos.0 - a[1]).abs() + (pos.1 - a[2]).abs();

        // 時間が足りず移動できない場合
        if dist > time_dif {
            return "No"
        }

        if (dist % 2 == 0 && time_dif % 2 == 0) || (dist % 2 != 0 && time_dif % 2 != 0) {
            // 座標を更新
            pos = (a[1], a[2]);
        } else {
            return "No"
        }
    }

    "Yes"
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<Vec<isize>>, &'static str);

    #[test]
    fn abc086_c() {
        let tests = [
            TestCase(2, vec![vec![3, 1, 2], vec![6, 1, 1]], "Yes"),
            TestCase(1, vec![vec![2, 100, 100]], "No"),
            TestCase(2, vec![vec![5, 1, 1], vec![100, 1, 1]], "No"),
            TestCase(1, vec![vec![1, 0, 1]], "Yes"),
            TestCase(2, vec![vec![6, 3, 3], vec![8, 1, 1]], "No"),
            TestCase(3, vec![vec![1, 1, 0], vec![2, 2, 0], vec![3, 3, 0]], "Yes"),
        ];

        for TestCase(n, t, expected) in tests {
            assert_eq!(run(n, t), expected);
        }
    }
}

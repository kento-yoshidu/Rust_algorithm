// https://atcoder.jp/contests/abc475/tasks/abc475_b

fn calc(a: usize) -> (usize, usize, usize) {
    let sen = (a + 999) / 1000;
    let rest = sen * 1000 - a;

    let x = rest / 100;
    let y = rest % 100 / 10;
    let z = rest % 10;

    (x, y, z)
}

fn run(_n: usize, a: Vec<usize>) -> (usize, usize, usize) {
    let mut x = 0;
    let mut y = 0;
    let mut z = 0;

    for a in a {
        let (xx, yy, zz) = calc(a);

        x += xx;
        y += yy;
        z += zz;
    }

    (z, y, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, Vec<usize>, (usize, usize, usize));

    #[test]
    fn abc475_b() {
        let tests = [
            TestCase(3, vec![1296, 110, 1], (13, 18, 24)),
            TestCase(12, vec![3141, 592, 65358, 9, 79, 323, 84, 6264, 3, 38327, 950, 28], (52, 59, 82)),
        ];

        for TestCase(n, a, expected) in tests {
            assert_eq!(run(n, a), expected);
        }
    }
}

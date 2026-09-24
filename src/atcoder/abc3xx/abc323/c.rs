// https://atcoder.jp/contests/abc323/tasks/abc323_c

use itertools::Itertools;

fn run(_n: usize, _m: usize, a: Vec<usize>, s: Vec<&str>) -> Vec<usize> {
    // 現時点でのスコアを集計
    let scores: Vec<usize> = s.iter()
        .enumerate()
        .map(|(i, v)| {
            v.chars()
                .enumerate()
                .map(|(j, c)| {
                    if c == 'o' {
                        a[j]
                    } else {
                        0
                    }
                })
                .sum::<usize>() + i + 1
        })
        .collect();

    // 最高得点
    let max = scores.iter().max().unwrap();

    let mut ans = Vec::new();

    for (i, score) in scores.iter().enumerate() {
        if score >= max {
            ans.push(0);
            continue
        }

        // まだ解いてない問題の得点
        let scores: Vec<usize> = s[i]
            .chars()
            .enumerate()
            .filter(|(_, c)| {
                *c == 'x'
            })
            .map(|(i,  _)| a[i])
            .sorted()
            .rev()
            .collect();

        let mut current_score = *score;
        let mut count = 0;

        for score in scores {
            current_score += score;
            count += 1;

            if current_score > *max {
                ans.push(count);
                break;
            }
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase(usize, usize, Vec<usize>, Vec<&'static str>, Vec<usize>);

    #[test]
    fn abc323_c() {
        let tests = [
            TestCase(4, 3, vec![1000, 500, 700, 2000], vec!["xxxo", "ooxx", "oxox"], vec![0, 1, 1]),
            TestCase(5, 5, vec![1000, 1500, 2000, 2000, 2500], vec!["xxxxx", "oxxxx", "xxxxx", "oxxxx", "oxxxx"], vec![1, 1, 1, 1, 0]),
            TestCase(7, 8, vec![500, 500, 500, 500, 500, 500, 500, 500], vec!["xxxxxxxx", "oxxxxxxx", "ooxxxxxx", "oooxxxxx", "ooooxxxx", "oooooxxx", "ooooooxx"], vec![7, 6, 5, 4, 3, 2, 0]),
        ];

        for TestCase(n, m, a, s, expected) in tests {
            assert_eq!(run(n, m, a, s), expected);
        }
    }
}

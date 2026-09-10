// https://atcoder.jp/contests/abc077/tasks/abc077_a

fn run(s: &str, t: &str) -> &'static str {
	if s.chars().eq(t.chars().rev()) {
		"YES"
	} else {
		"NO"
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	struct TestCase(&'static str, &'static str, &'static str);

	#[test]
	fn abc077_a() {
		let tests = [
			TestCase("pot", "top", "YES"),
			TestCase("tab", "bet", "NO"),
			TestCase("eye", "eel", "NO"),
		];

		for TestCase(s, t, expected) in tests {
			assert_eq!(run(s, t), expected);
		}
	}
}

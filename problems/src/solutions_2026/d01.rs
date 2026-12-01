use itertools::Itertools;

use super::*;

type Base = u32; // Type that generally fits the data worked on (sint / uint, width, float, etc.)
pub static PROBLEM: Problem = Problem::new(2026, 1, Some(solver_a), Some(solver_b));

const TOP_K: usize = 3;

pub fn solver_a(input: &str) -> AocResult {
  prepare_input(input)
    .k_largest_by_key(TOP_K, |(_, count)| *count)
    .map(|(v, _)| v)
    .product::<Base>()
    .into()
}

pub fn solver_b(input: &str) -> AocResult {
  prepare_input(input)
    .k_smallest_by_key(TOP_K, |(_, count)| *count)
    .map(|(v, _)| v)
    .product::<Base>()
    .into()
}

pub fn prepare_input(input: &str) -> std::collections::hash_map::IntoIter<Base, usize> {
  input.trim().lines().flat_map(|v| v.parse::<Base>()).counts().into_iter()
}

/// Make sure we're passing the test cases.
#[cfg(test)]
mod test {
  use super::*;

  const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

  #[test]
  fn test_a() {
    assert_eq!(solver_a(INPUT), "186276".into());
  }

  #[test]
  fn test_b() {
    assert_eq!(solver_b(INPUT), "193050".into());
  }
}

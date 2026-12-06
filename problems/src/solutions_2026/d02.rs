use Waypoint::*;

use super::*;

pub static PROBLEM: Problem = Problem::new(2026, 2, Some(solver_a), Some(solver_b));

pub fn solver_a(input: &str) -> AocResult {
  parse(input)
    .fold((0, Waypoint::default()), |(sum, prev), curr| (sum + curr.distance(prev), curr))
    .0
    .into()
}

pub fn solver_b(input: &str) -> AocResult {
  let mut sum = 0;
  let mut prev = Waypoint::default();

  // Initialize counts.
  let mut counts = [0; Waypoint::NUM_VARIANTS];
  for wp in parse(input) {
    counts[wp as usize] += 1;
  }

  // Pick and sum the highest scoring waypoint, as long as one exists.
  while let Some((wp, dist)) = Waypoint::VARIANTS
    .iter()
    .filter_map(|&wp| (counts[wp as usize] > 0).then_some((wp, wp.distance(prev))))
    .max_by_key(|(_, dist)| *dist)
  {
    sum += dist;

    counts[wp as usize] -= 1;
    prev = wp;
  }

  sum.into()
}

fn parse(input: &str) -> impl Iterator<Item = Waypoint> {
  input.trim().as_bytes().iter().map(|c| match c {
    b'r' => Red,
    b'o' => Orange,
    b'y' => Yellow,
    b'g' => Green,
    b'b' => Blue,
    b'v' => Violet,
    _ => unreachable!(),
  })
}

#[derive(Debug, Default, Copy, Clone)]
enum Waypoint {
  #[default]
  Red,
  Orange,
  Yellow,
  Green,
  Blue,
  Violet,
}

impl Waypoint {
  const NUM_VARIANTS: usize = Self::VARIANTS.len();
  const VARIANTS: &[Waypoint] = &[Red, Orange, Yellow, Green, Blue, Violet];

  fn distance(&self, b: Self) -> u32 /* Should proly be usize, but u32 runs faster */ {
    let n = Self::NUM_VARIANTS as u32;

    let safe_dist = n + *self as u32 - b as u32;
    if safe_dist > n {
      return safe_dist - n;
    }

    safe_dist
  }
}

/// Make sure we're passing the test cases.
#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_a() {
    assert_eq!(solver_a("obbvb"), "16".into());
    assert_eq!(solver_a("roygbv"), "11".into());
    assert_eq!(solver_a("vbgyor"), "30".into());
    assert_eq!(solver_a("vvvvvv"), "35".into());
  }

  #[test]
  fn test_b() {
    assert_eq!(solver_b("rybryb"), "32".into());
    assert_eq!(solver_b("vrvbvg"), "33".into());
    assert_eq!(solver_b("groovyyoyo"), "55".into());
    assert_eq!(solver_b("roygbvroygbvroygbv"), "103".into());
  }
}

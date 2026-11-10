use itertools::Itertools;

use super::*;

type Base = u64; // Type that generally fits the data worked on (sint / uint, width, float, etc.)
pub static PROBLEM: Problem = Problem::new(2025, 6, Some(solver_a), Some(solver_b));

pub fn solver_a(input: &str) -> AocResult {
  let (nums, operators) = parse(input)?;
  let mut nums = nums.lines().map(|s| s.split_whitespace().flat_map(str::parse::<Base>));

  // Initialize vectors from the first row.
  let mut vals = nums
    .next()
    .ok_or("At least one line of input is required")?
    .map(|n| vec![n])
    .collect::<Vec<_>>();

  // Fill remaining vals in Cephalopod math order.
  for (n, v) in nums.flat_map(|v| v.enumerate()) {
    vals[n].push(v);
  }

  // Solve the problem by doing tha math :)
  vals
    .iter()
    .zip(operators.split_whitespace().flat_map(str::parse))
    .map(|(nums, op)| match op {
      Ops::Mul => nums.iter().product::<Base>(),
      Ops::Add => nums.iter().sum::<Base>(),
    })
    .sum::<Base>()
    .into()
}

pub fn solver_b(input: &str) -> AocResult {
  let (nums, operators) = parse(input)?;
  let nums: Vec<_> = nums.lines().map(|s| s.as_bytes()).collect(); // It's much faster doing this once.

  let mut sum: Base = 0;
  let mut ops = operators.chars().enumerate().peekable();

  while let Some((n, o)) = ops.next() {
    let current_operator: Ops = o.try_into().map_err(|_| "Failed to parse operator")?;

    // Find the bounds of this operation (minus the separator column if one exists).
    // Also advances the iterator to the next acutal operator.
    let end = ops.take_while_ref(|(_, c)| *c == ' ').last().map(|(n, _)| n).unwrap_or(n) - ops.peek().is_some() as usize;

    // We stan TRUE Cephalopod math order!
    let vals = (n..=end).map(|i| {
      nums.iter().map(|s| s[i]).fold(0, |acc, v| match v {
        b'0'..=b'9' => acc * 10 + (v - b'0') as Base,
        _ => acc,
      })
    });

    sum += match current_operator {
      Ops::Mul => vals.product::<Base>(),
      Ops::Add => vals.sum::<Base>(),
    }
  }

  sum.into()
}

fn parse(input: &str) -> Result<(&str, &str), Box<dyn std::error::Error>> {
  input.trim_matches('\n').rsplit_once("\n").ok_or("Operator line not found".into())
}

#[derive(Debug)]
enum Ops {
  Mul,
  Add,
}

impl std::str::FromStr for Ops {
  type Err = ();

  fn from_str(value: &str) -> Result<Self, Self::Err> {
    match value.trim() {
      "*" => Ok(Ops::Mul),
      "+" => Ok(Ops::Add),
      _ => Err(()),
    }
  }
}

impl TryFrom<char> for Ops {
  type Error = ();

  fn try_from(value: char) -> Result<Self, Self::Error> {
    match value {
      '*' => Ok(Ops::Mul),
      '+' => Ok(Ops::Add),
      _ => Err(()),
    }
  }
}

/// Make sure we're passing the test cases.
#[cfg(test)]
mod test {
  use super::*;

  // Thanks rustfmt :sob:
  const INPUT: &str = "123 328  51 64\x20
 45 64  387 23\x20
  6 98  215 314
*   +   *   +  ";

  #[test]
  fn test_a() {
    assert_eq!(solver_a(INPUT), "4277556".into());
  }

  #[test]
  fn test_b() {
    assert_eq!(solver_b(INPUT), "3263827".into());
  }
}

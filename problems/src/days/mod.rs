use aoc_plumbing::problem::{AocResult, Problem};

// Let's make sure modules can easily import whatever they need.
use crate::utils::*;

/// Convenient access to every solver.
pub static DAYS: &[&Problem] = &[
  &d01::PROBLEM,
  &d02::PROBLEM,
  &d03::PROBLEM,
  &d04::PROBLEM,
  &d05::PROBLEM,
  &d06::PROBLEM,
];

mod d01;
mod d02;
mod d03;
mod d04;
mod d05;
mod d06;

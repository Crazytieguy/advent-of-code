use std::{borrow::Cow, collections::HashMap};

use advent_2026::{BasicSolution, Solution};
use itertools::Itertools;

struct Day;

impl BasicSolution for Day {
    const INPUT: &'static str = include_str!("data.txt");
    const SAMPLE_INPUT: &'static str = include_str!("sample.txt");

    type Shared = HashMap<u32, usize>;
    type Answer = u32;

    const SAMPLE_ANSWER_A: Self::TestAnswer = 186276;
    const SAMPLE_ANSWER_B: Self::TestAnswer = 193050;

    fn shared(input: &'static str) -> anyhow::Result<Self::Shared> {
        input
            .lines()
            .map(str::parse::<u32>)
            .process_results(|iter| iter.counts())
            .map_err(anyhow::Error::from)
    }

    fn part_a(counts: Cow<Self::Shared>) -> anyhow::Result<Self::Answer> {
        Ok(counts
            .iter()
            .k_largest_by_key(3, |&(_, v)| v)
            .map(|(k, _)| k)
            .product())
    }

    fn part_b(counts: Self::Shared) -> anyhow::Result<Self::Answer> {
        Ok(counts
            .iter()
            .k_smallest_by_key(3, |&(_, v)| v)
            .map(|(k, _)| k)
            .product())
    }
}

fn main() -> anyhow::Result<()> {
    Day::main()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a() -> anyhow::Result<()> {
        Day::test_part_a()
    }

    #[test]
    fn b() -> anyhow::Result<()> {
        Day::test_part_b()
    }
}

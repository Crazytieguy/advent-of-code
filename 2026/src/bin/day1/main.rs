use std::{borrow::Cow, cmp::Reverse, collections::HashMap};

use advent_2026::{BasicSolution, Solution};
use itertools::Itertools;
use winnow::{Parser, ascii::dec_uint};

struct Day;

impl BasicSolution for Day {
    const INPUT: &'static str = include_str!("data.txt");
    const SAMPLE_INPUT: &'static str = include_str!("sample.txt");

    type Shared = Vec<u32>;
    type Answer = u32;

    const SAMPLE_ANSWER_A: Self::TestAnswer = 186276;
    const SAMPLE_ANSWER_B: Self::TestAnswer = 193050;

    fn shared(input: &'static str) -> anyhow::Result<Self::Shared> {
        input
            .lines()
            .map(|line| line_parser.parse(line).map_err(anyhow::Error::msg))
            .collect()
    }

    fn part_a(shared: Cow<Self::Shared>) -> anyhow::Result<Self::Answer> {
        let mut counts = HashMap::<u32, u32>::new();
        for i in shared.iter() {
            *counts.entry(*i).or_default() += 1
        }
        let counts = counts
            .into_iter()
            .sorted_unstable_by_key(|&(k, v)| Reverse((v, k)))
            .collect_vec();
        Ok(counts.into_iter().take(3).map(|(k, _v)| k).product())
    }

    fn part_b(shared: Self::Shared) -> anyhow::Result<Self::Answer> {
        let mut counts = HashMap::<u32, u32>::new();
        for i in shared {
            *counts.entry(i).or_default() += 1
        }
        let counts = counts
            .into_iter()
            .sorted_unstable_by_key(|&(k, v)| (v, k))
            .collect_vec();
        Ok(counts.into_iter().take(3).map(|(k, _v)| k).product())
    }
}

fn line_parser(input: &mut &'static str) -> winnow::Result<u32> {
    dec_uint::<_, u32, _>.parse_next(input)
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

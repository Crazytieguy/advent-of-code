use std::{borrow::Cow, iter::once};

use advent_2026::{BasicSolution, Solution};
use itertools::Itertools;

struct Day;

impl BasicSolution for Day {
    const INPUT: &'static str = include_str!("data.txt");
    const SAMPLE_INPUT: &'static str = include_str!("sample.txt");
    const SAMPLE_INPUT_B: &'static str = "rybryb";

    type Shared = &'static str;
    type Answer = usize;

    const SAMPLE_ANSWER_A: Self::TestAnswer = 16;
    const SAMPLE_ANSWER_B: Self::TestAnswer = 32;

    fn shared(input: &'static str) -> anyhow::Result<Self::Shared> {
        Ok(input.trim())
    }

    fn part_a(instructions: Cow<Self::Shared>) -> anyhow::Result<Self::Answer> {
        Ok(once('r')
            .chain(instructions.chars())
            .tuple_windows::<(_, _)>()
            .map(distance)
            .sum())
    }

    fn part_b(instructions: Self::Shared) -> anyhow::Result<Self::Answer> {
        let mut counts = instructions.chars().counts();
        let mut cur_color = 'r';
        let mut total = 0;
        while let Some((&next_color, next_count)) = counts
            .iter()
            .max_by_key(|&(&c, _)| distance((cur_color, c)))
        {
            total += distance((cur_color, next_color)) + (next_count - 1) * 6;
            cur_color = next_color;
            counts.remove(&cur_color);
        }
        Ok(total)
    }
}

const ORDER: &str = "roygbv";

fn distance((from, to): (char, char)) -> usize {
    ORDER
        .chars()
        .cycle()
        .skip_while(|&c| c != from)
        .skip(1)
        .take_while_inclusive(|&c| c != to)
        .count()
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

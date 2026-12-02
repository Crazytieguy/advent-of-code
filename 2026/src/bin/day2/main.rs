use std::borrow::Cow;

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

    fn part_a(program: Cow<Self::Shared>) -> anyhow::Result<Self::Answer> {
        Ok(program.chars().map(get_travel_func()).sum())
    }

    fn part_b(program: Self::Shared) -> anyhow::Result<Self::Answer> {
        let counts = program.chars().counts();
        let mut travel = get_travel_func();
        Ok(COLORS
            .chars()
            .rev()
            .filter_map(|color| {
                let full_cycles = counts.get(&color)? - 1;
                Some(travel(color) + full_cycles * COLORS.len())
            })
            .sum())
    }
}

fn get_travel_func() -> impl FnMut(char) -> usize {
    let mut colors = COLORS.chars().cycle();
    move |to| {
        colors
            .by_ref()
            .take_while_inclusive(|&color| to != color)
            .count()
    }
}

const COLORS: &str = "oygbvr";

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

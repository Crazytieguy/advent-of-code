use std::{borrow::Cow, collections::BTreeSet};

use advent_2026::{BasicSolution, Solution};
use itertools::Itertools;

struct Day;

impl BasicSolution for Day {
    const INPUT: &'static str = include_str!("data.txt");
    const SAMPLE_INPUT: &'static str = include_str!("sample.txt");

    type Shared = BTreeSet<(usize, usize)>;
    type Answer = usize;

    const SAMPLE_ANSWER_A: Self::TestAnswer = 1;
    const SAMPLE_ANSWER_B: Self::TestAnswer = 5;

    fn shared(input: &'static str) -> anyhow::Result<Self::Shared> {
        Ok(input
            .lines()
            .enumerate()
            .flat_map(|(i, line)| line.bytes().positions(|b| b == b'#').map(move |j| (i, j)))
            .collect())
    }

    fn part_a(trees: Cow<Self::Shared>) -> anyhow::Result<Self::Answer> {
        Ok(trees
            .iter()
            .chunk_by(|(i, _)| i)
            .into_iter()
            .map(|(i, row)| {
                row.array_combinations()
                    .filter(|&[&(_, a), &(_, b)]| {
                        let next_row_idx = i + b - a;
                        trees.contains(&(next_row_idx, a)) && trees.contains(&(next_row_idx, b))
                    })
                    .count()
            })
            .sum())
    }

    fn part_b(trees: Self::Shared) -> anyhow::Result<Self::Answer> {
        Ok(trees
            .iter()
            .array_combinations()
            .filter(|&[&(ia, ja), &(ib, jb)]| {
                if jb <= ja {
                    // already covered
                    return false;
                }
                let ic = ia + jb - ja;
                let Some(jc) = ja.checked_sub(ib - ia) else {
                    return false;
                };
                let id = ic + ib - ia;
                let jd = jc + jb - ja;
                trees.contains(&(ic, jc)) && trees.contains(&(id, jd))
            })
            .count())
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

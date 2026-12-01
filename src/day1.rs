use std::collections::HashMap;

use crate::{
    parser_utils::{chr, nat, whitespace},
    Day,
};
use parser_combinators::Parser;

pub struct Day1;

fn sorted_counts(input: <Day1 as Day>::Input) -> Vec<(u64, u64)> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    input.into_iter().for_each(|n| {
        counts.entry(n).and_modify(|c| *c += 1).or_insert(1);
    });
    let mut vec_counts: Vec<_> = counts.into_iter().collect();
    vec_counts.sort_by_key(|(_, c)| *c);
    vec_counts
}

impl Day for Day1 {
    type Input = Vec<u64>;

    fn day_number() -> i32 {
        1
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        nat().sep_end_by1(chr('\n'))
    }

    fn solve_easy(input: Self::Input) -> u64 {
        let mut counts = sorted_counts(input);
        counts.reverse();
        counts[0].0 * counts[1].0 * counts[2].0
    }

    fn solve_hard(input: Self::Input) -> u64 {
        let mut counts = sorted_counts(input);
        counts[0].0 * counts[1].0 * counts[2].0
    }
}

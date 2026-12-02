use std::{cmp::Reverse, collections::HashMap};

use crate::{
    parser_utils::{chr, nat},
    utils::count,
    Day,
};
use parser_combinators::Parser;

pub struct Day1;

impl Day for Day1 {
    type Input = Vec<u64>;

    fn day_number() -> i32 {
        1
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        nat().sep_end_by1(chr('\n'))
    }

    fn solve_easy(input: Self::Input) -> u64 {
        let mut counts = count(input).into_iter().collect::<Vec<_>>();
        counts.sort_by_key(|(_, c)| Reverse(*c));
        counts[0].0 * counts[1].0 * counts[2].0
    }

    fn solve_hard(input: Self::Input) -> u64 {
        let mut counts = count(input).into_iter().collect::<Vec<_>>();
        counts.sort_by_key(|(_, c)| *c);
        counts[0].0 * counts[1].0 * counts[2].0
    }
}

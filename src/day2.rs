use std::cmp::Reverse;

use crate::{
    parser_utils::{chr, whitespace},
    utils::count,
    Day,
};
use parser_combinators::{choice, Parser};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn index(&self) -> u64 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }
}

pub struct Day2;

impl Day for Day2 {
    type Input = Vec<Color>;

    fn day_number() -> i32 {
        2
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        choice([
            chr('r').map_const(Color::Red),
            chr('o').map_const(Color::Orange),
            chr('y').map_const(Color::Yellow),
            chr('g').map_const(Color::Green),
            chr('b').map_const(Color::Blue),
            chr('v').map_const(Color::Violet),
        ])
        .many1()
        .seql(whitespace())
    }

    fn solve_easy(input: Self::Input) -> u64 {
        let mut distance = 0;
        let mut current_color = Color::Red;
        for waypoint in input {
            let mut movement = (6 + waypoint.index() - current_color.index()) % 6;
            if movement == 0 {
                movement = 6
            }
            distance += movement;
            current_color = waypoint;
        }
        distance
    }

    fn solve_hard(input: Self::Input) -> u64 {
        let mut counts = count(input);

        let mut distance = counts.remove(&Color::Red).unwrap_or_default() * 6;

        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|&x| Reverse(x.0.index()));

        let mut current_color = Color::Red;
        for (next_color, count) in counts {
            distance += (6 + next_color.index() - current_color.index()) % 6;
            distance += (count - 1) * 6;
            current_color = next_color;
        }

        distance
    }
}

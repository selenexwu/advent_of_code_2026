use crate::{parser_utils::chr, Day};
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

pub struct Day4;

impl Day for Day4 {
    type Input = Vec<Vec<Option<Color>>>;

    fn day_number() -> i32 {
        4
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        choice([
            chr('r').map_const(Some(Color::Red)),
            chr('o').map_const(Some(Color::Orange)),
            chr('y').map_const(Some(Color::Yellow)),
            chr('g').map_const(Some(Color::Green)),
            chr('b').map_const(Some(Color::Blue)),
            chr('v').map_const(Some(Color::Violet)),
            chr('?').map_const(None),
        ])
        .many1()
        .sep_end_by1(chr('\n'))
    }

    fn solve_easy(input: Self::Input) -> u64 {
        let mut total = 0;
        for barcode in input {
            'len_loop: for len in 1..=barcode.len() {
                let mut instructions = vec![None; len];
                for chunk in barcode.chunks(len) {
                    for i in 0..chunk.len() {
                        match (instructions[i], chunk[i]) {
                            (None, Some(c2)) => instructions[i] = Some(c2),
                            (Some(c1), Some(c2)) if c1 != c2 => continue 'len_loop,
                            _ => (),
                        }
                    }
                }
                total += len;
                break 'len_loop;
            }
        }
        total as u64
    }

    fn solve_hard(input: Self::Input) -> u64 {
        Self::solve_easy(vec![input.into_iter().flatten().collect()])
    }
}

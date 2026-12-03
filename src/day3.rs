use crate::{
    grid::{parse_grid, Grid},
    parser_utils::chr,
    Day,
};
use parser_combinators::{choice, Parser};

pub struct Day3;

impl Day for Day3 {
    type Input = Grid<bool>;

    fn day_number() -> i32 {
        3
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        parse_grid(choice([
            chr('#').map_const(true),
            chr('.').map_const(false),
        ]))
    }

    fn solve_easy(input: Self::Input) -> u64 {
        input
            .index_iter()
            .flat_map(|top_left| {
                (1..((input.width() - top_left.x).min(input.height() - top_left.y))).filter({
                    let input = &input;
                    move |i| {
                        input[top_left]
                            && input[top_left + (*i, *i).into()]
                            && input[top_left + (0, *i).into()]
                            && input[top_left + (*i, 0).into()]
                    }
                })
            })
            .count() as u64
    }

    fn solve_hard(input: Self::Input) -> u64 {
        let in_bounds_and_tree = |point| input.in_bounds(point) && input[point];
        input
            .index_iter()
            .flat_map(|top_left| {
                (1..(input.width() - top_left.x)).flat_map({
                    let input = &input;
                    move |dx| {
                        (0..(input.height() - top_left.y)).filter(move |&dy| {
                            input[top_left]
                                && input[top_left + (dx, dy).into()]
                                && in_bounds_and_tree(top_left + (dx - dy, dx + dy).into())
                                && in_bounds_and_tree(top_left + (-dy, dx).into())
                        })
                    }
                })
            })
            .count() as u64
    }
}

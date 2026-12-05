use std::collections::{HashMap, HashSet};

use crate::{
    graph::Graph,
    parser_utils::{chr, keyword, nat, whitespace},
    Day,
};
use parser_combinators::Parser;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    App(u64),
    Mult(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Backspace,
}

impl Button {
    fn apply(&self, x: u64) -> u64 {
        match self {
            Button::App(y) => x * 10 + y,
            Button::Mult(y) => x * y,
            Button::Div(y) => x / y,
            Button::Replace(y, z) => x
                .to_string()
                .replace(&y.to_string(), &z.to_string())
                .parse()
                .expect("replace"),
            Button::Oct => format!("{x:o}").parse().expect("oct"),
            Button::Backspace => x / 10,
        }
    }
}

pub struct Day5;

impl Day for Day5 {
    type Input = Vec<Button>;

    fn day_number() -> i32 {
        5
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        chr('[')
            .seqr(
                ((nat().seql(keyword("->")), nat()).map(|(n1, n2)| Button::Replace(n1, n2)))
                    .disj(chr('*').seqr(nat()).map(|n| Button::Mult(n)))
                    .disj(chr('/').seqr(nat()).map(|n| Button::Div(n)))
                    .disj(nat().map(|n| Button::App(n)))
                    .disj(keyword("oct").map(|_| Button::Oct))
                    .disj(keyword("bksp").map(|_| Button::Backspace)),
            )
            .seql(chr(']'))
            .sep_end_by1(whitespace())
    }

    fn solve_easy(input: Self::Input) -> u64 {
        let mut reachable: HashSet<u64> = HashSet::new();
        for b1 in &input {
            for b2 in &input {
                for b3 in &input {
                    reachable.insert(b1.apply(b2.apply(b3.apply(0))));
                }
            }
        }
        reachable.iter().sum()
    }

    fn solve_hard(input: Self::Input) -> u64 {
        let button_graph = |&x: &u64| {
            if x > 9999 {
                None
            } else {
                let mut out = HashMap::new();
                for &b in &input {
                    let y = b.apply(x);
                    if y <= 9999 {
                        out.insert(y, b);
                    }
                }
                Some(out)
            }
        };
        button_graph.bfs(0).sum()
    }
}

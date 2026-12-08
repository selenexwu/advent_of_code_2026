use std::collections::HashMap;

use crate::{
    grid::Point,
    parser_utils::{chr, keyword, nat, whitespace},
    Day,
};
use parser_combinators::{read, Parser};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    At(Point),
    Offset(Point, String),
    Between(String, String),
}

pub struct Day7;

impl Day7 {
    fn find_everything(input: <Day7 as Day>::Input) -> HashMap<String, Point> {
        let mut deps: HashMap<&str, Vec<(&str, &Instruction)>> = HashMap::new();
        let mut known: HashMap<&str, Point> = HashMap::new();
        for (loc, inst) in &input {
            match inst {
                Instruction::At(point) => {
                    known.insert(loc, *point);
                }
                Instruction::Offset(_, other) => {
                    deps.entry(loc).or_default().push((loc, inst));
                    deps.entry(other).or_default().push((loc, inst));
                }
                Instruction::Between(start, end) => {
                    deps.entry(loc).or_default().push((loc, inst));
                    deps.entry(start).or_default().push((loc, inst));
                    deps.entry(end).or_default().push((loc, inst));
                }
            };
        }
        let relevant_to = |loc: &str| {
            deps.get(loc)
                .unwrap()
                .iter()
                .flat_map(|(l, i)| match i {
                    Instruction::At(_) => vec![*l],
                    Instruction::Offset(_, other) => vec![l, other.as_str()],
                    Instruction::Between(start, end) => vec![l, start.as_str(), end.as_str()],
                })
                .filter(|l| *l != loc)
                .collect::<Vec<_>>()
        };
        let mut check: Vec<&str> = known.iter().flat_map(|(k, _)| relevant_to(k)).collect();
        while let Some(loc) = check.pop() {
            if known.contains_key(loc) {
                continue;
            }

            for (iloc, inst) in deps.get(loc).unwrap() {
                match inst {
                    Instruction::At(_) => unreachable!(),
                    Instruction::Offset(offset, other) => {
                        if loc == *iloc {
                            if let Some(other_pos) = known.get(other.as_str()) {
                                known.insert(loc, *other_pos + *offset);
                                check.extend(relevant_to(loc));
                            }
                        } else if loc == *other {
                            if let Some(iloc_pos) = known.get(iloc) {
                                known.insert(loc, *iloc_pos - *offset);
                                check.extend(relevant_to(loc));
                            }
                        }
                    }
                    Instruction::Between(start, end) => {
                        if loc == *iloc {
                            if let Some(start_pos) = known.get(start.as_str()) {
                                if let Some(end_pos) = known.get(end.as_str()) {
                                    known.insert(loc, center(*start_pos, *end_pos));
                                    check.extend(relevant_to(loc));
                                }
                            }
                        } else if loc == *start {
                            if let Some(iloc_pos) = known.get(iloc) {
                                if let Some(end_pos) = known.get(end.as_str()) {
                                    known.insert(loc, *iloc_pos + *iloc_pos - *end_pos);
                                    check.extend(relevant_to(loc));
                                }
                            }
                        } else if loc == *end {
                            if let Some(iloc_pos) = known.get(iloc) {
                                if let Some(start_pos) = known.get(start.as_str()) {
                                    known.insert(loc, *iloc_pos + *iloc_pos - *start_pos);
                                    check.extend(relevant_to(loc));
                                }
                            }
                        }
                    }
                }
            }
        }
        known.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
    }
}

impl Day for Day7 {
    type Input = Vec<(String, Instruction)>;

    fn day_number() -> i32 {
        7
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        let loc = || {
            read()
                .satisfy(|c: &&char| c.is_ascii_uppercase())
                .many1()
                .map(|cs| cs.into_iter().collect::<String>())
        };
        let offset = || {
            ((chr('+').map_const(1)).disj(chr('-').map_const(-1)), nat())
                .map(|(sign, n): (i64, i64)| sign * n)
        };
        (
            loc(),
            (keyword(" is at ").seqr(
                ((nat(), chr(',')), nat()).map(|((x, _), y)| Instruction::At(Point { x, y })),
            ))
            .disj(
                keyword(" is between ")
                    .seqr(((loc(), keyword(" and ")), loc()))
                    .map(|((l1, _), l2)| Instruction::Between(l1, l2)),
            )
            .disj(
                keyword(" is ")
                    .seqr(((((offset(), chr(',')), offset()), keyword(" from ")), loc()))
                    .map(|((((x, _), y), _), l)| Instruction::Offset(Point { x, y }, l)),
            ),
        )
            .sep_end_by1(whitespace())
    }

    fn solve_easy(input: Self::Input) -> u64 {
        println!("{:?}", Self::find_everything(input).get("SHOVEL").unwrap());
        0
    }

    fn solve_hard(mut input: Self::Input) -> u64 {
        println!("{:?}", Self::find_everything(input.clone()).len());
        let mut extra: Vec<(String, String)> = Vec::new();
        for (loc, inst) in &input {
            for (loc2, inst2) in &input {
                if loc != loc2 && inst == inst2 {
                    // println!("{loc:?} {loc2:?} {inst:?}");
                    extra.push((loc.clone(), loc2.clone()));
                }
            }
        }
        input.extend(
            extra
                .into_iter()
                .map(|(l1, l2)| (l1, Instruction::Offset((0, 0).into(), l2))),
        );

        // println!("{:?}", Self::find_everything(input).get("X").unwrap());
        println!("{:?}", Self::find_everything(input.clone()).len());
        println!("{:?}", Self::find_everything(input).get("HS").unwrap());
        0
    }
}

fn center(p1: Point, p2: Point) -> Point {
    Point {
        x: (p1.x + p2.x) / 2,
        y: (p1.y + p2.y) / 2,
    }
}

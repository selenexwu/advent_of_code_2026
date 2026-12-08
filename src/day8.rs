use crate::{
    parser_utils::{keyword, nat, whitespace},
    utils::quadratic_formula,
    Day,
};
use parser_combinators::{read, Parser};

pub struct Day8;

impl Day8 {
    fn extend_to(seed: String, target: usize) -> String {
        let mut extended = seed;
        let mut i = 0;
        while extended.len() < target {
            let extension: String = (&extended[i..=i + i]).chars().rev().collect();
            extended.push_str(&extension);
            i += 1;
        }
        extended
    }
}

impl Day for Day8 {
    type Input = (String, usize, usize);

    fn day_number() -> i32 {
        8
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        (
            (
                keyword("Seed: ").seqr(
                    read()
                        .satisfy(|c: &&char| c.is_ascii_lowercase())
                        .many1()
                        .map(|cs| cs.into_iter().collect()),
                ),
                keyword("\nPassword start: ").seqr(nat()),
            ),
            keyword("\nPassword length: ").seqr(nat()),
        )
            .seql(whitespace())
            .map(|((a, b), c)| (a, b, c))
    }

    fn solve_easy(input: Self::Input) -> u64 {
        let (seed, pass_start, pass_len) = input;
        let pass_start = pass_start - 1;
        let extended = Self::extend_to(seed, pass_start + pass_len);
        println!("{}", &extended[pass_start..pass_start + pass_len]);
        0
    }

    fn solve_hard(input: Self::Input) -> u64 {
        let seed = input.0;
        let pass_start = input.1 - 1 + 100000000000000;
        // let pass_start = input.1 - 1;
        let pass_len = input.2;

        // let seed = "abcde";
        // let pass_start = 52 - 1;
        // let pass_len = 8;

        let extended = Self::extend_to(seed.to_string(), 10000);

        let mut res = Vec::new();
        for i in 0..pass_len {
            let mut pos = pass_start + i;
            while pos > 10000 {
                let growth_amount = pos - seed.len();
                // solve n^2 + n - 2g = 0
                let (_, step) = quadratic_formula(1.0, 1.0, -2.0 * growth_amount as f64).unwrap();
                println!("{step}");
                let step = step as usize;
                println!("{step}");
                let step_start = step * (step + 1) / 2 + seed.len();
                let step_index = pos - step_start;
                println!("{step_start} {step_index}");
                let new_pos = step + step - step_index;
                println!("{new_pos}");
                pos = new_pos;
            }
            res.push(extended.chars().nth(pos).unwrap());
        }
        println!("{}", res.into_iter().collect::<String>());
        todo!()
    }
}

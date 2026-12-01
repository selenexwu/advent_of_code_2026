use std::env::args;

use aoc_2025::{
    day1::Day1, day10::Day10, day2::Day2, day3::Day3, day4::Day4, day5::Day5, day6::Day6,
    day7::Day7, day8::Day8, day9::Day9, Day,
};

fn main() {
    let args: Vec<_> = args().skip(1).take(3).collect();

    let day_number: usize = args[0].parse().expect("first argument is day number");

    let include_hard = args.len() >= 2;

    let mut filename: Option<String> = None;
    if args.len() >= 3 {
        filename = Some(args[2].clone());
    }

    let days = [
        Day1::run,
        Day2::run,
        Day3::run,
        Day4::run,
        Day5::run,
        Day6::run,
        Day7::run,
        Day8::run,
        Day9::run,
        Day10::run,
    ];
    days[day_number - 1](filename, include_hard);
}

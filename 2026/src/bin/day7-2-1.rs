use common::datastructs::vec2::Vec2;
use nom::{
    IResult,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, newline},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair, tuple},
};
use std::{collections::HashMap, time::Instant};
use z3::ast::{self, Ast, Bool};
use z3::{Solver, ast::Int};
// For number types
use nom::character::complete as cnom;

fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day7.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn solve(input: &str) -> String {
    let input_lines = parse(input).unwrap().1;

    let mut vars = HashMap::new();
    let solver = Solver::new();

    for line in input_lines {
        match line {
            LineType::CharAt(a, vec2) => {
                let var_a = vars
                    .entry(a.to_string())
                    .or_insert((
                        Int::fresh_const(&("x".to_string() + a)),
                        Int::fresh_const(&("y".to_string() + a)),
                    ))
                    .to_owned();

                let x = Int::from_i64(vec2.x as i64);
                let y = Int::from_i64(vec2.y as i64);

                solver.assert(var_a.0.eq(&x));
                solver.assert(var_a.1.eq(&y));
            }
            LineType::CharRelativeToChar(a, b, vec2) => {
                let var_a = vars
                    .entry(a.to_string())
                    .or_insert((
                        Int::fresh_const(&("x".to_string() + a)),
                        Int::fresh_const(&("y".to_string() + a)),
                    ))
                    .to_owned();

                let var_b = vars
                    .entry(b.to_string())
                    .or_insert((
                        Int::fresh_const(&("x".to_string() + b)),
                        Int::fresh_const(&("y".to_string() + b)),
                    ))
                    .to_owned();

                let x = Int::from_i64(vec2.x as i64) + var_b.0;
                let y = Int::from_i64(vec2.y as i64) + var_b.1;

                solver.assert(var_a.0.eq(&x));
                solver.assert(var_a.1.eq(&y));
            }
            LineType::CharBetweenCharAndChar(a, b, c) => {
                let var_a = vars
                    .entry(a.to_string())
                    .or_insert((
                        Int::fresh_const(&("x".to_string() + a)),
                        Int::fresh_const(&("y".to_string() + a)),
                    ))
                    .to_owned();

                let var_b = vars
                    .entry(b.to_string())
                    .or_insert((
                        Int::fresh_const(&("x".to_string() + b)),
                        Int::fresh_const(&("y".to_string() + b)),
                    ))
                    .to_owned();

                let var_c = vars
                    .entry(c.to_string())
                    .or_insert((
                        Int::fresh_const(&("x".to_string() + c)),
                        Int::fresh_const(&("y".to_string() + c)),
                    ))
                    .to_owned();

                let x = var_b.0 + &var_c.0;
                let y = var_b.1 + &var_c.1;

                solver.assert(var_a.0.eq(&(x / 2)));
                solver.assert(var_a.1.eq(&(y / 2)));
            }
        };
    }

    let (x, y) = vars.get("X").unwrap();

    dbg!(solver.solutions([x, y], false).take(10).collect::<Vec<_>>());
    "".to_string()
}

#[derive(Debug)]
enum LineType<'a> {
    CharAt(&'a str, Vec2),
    CharRelativeToChar(&'a str, &'a str, Vec2),
    CharBetweenCharAndChar(&'a str, &'a str, &'a str),
}
fn parse(input: &str) -> IResult<&str, Vec<LineType>> {
    use LineType::*;
    separated_list1(
        newline,
        alt((
            // is at
            map(
                tuple((
                    alpha1,
                    preceded(
                        tag(" is at "),
                        separated_pair(cnom::i32, tag(","), cnom::i32),
                    ),
                )),
                |(c, (x, y))| CharAt(c, Vec2::new(x, y)),
            ),
            // is between
            map(
                tuple((
                    alpha1,
                    preceded(
                        tag(" is between "),
                        separated_pair(alpha1, tag(" and "), alpha1),
                    ),
                )),
                |(a, (b, c))| CharBetweenCharAndChar(a, b, c),
            ),
            // is coord from
            map(
                tuple((
                    alpha1,
                    preceded(tag(" is "), separated_pair(cnom::i32, tag(","), cnom::i32)),
                    preceded(tag(" from "), alpha1),
                )),
                |(a, (x, y), c)| CharRelativeToChar(a, c, Vec2::new(x, y)),
            ),
        )),
    )(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(solve(ti), "10185,13797".to_string());
    }
}

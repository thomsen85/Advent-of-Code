use common::datastructs::vec2::Vec2;
use nom::{
    IResult,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, multispace0, multispace1, newline, space0, space1},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair, tuple},
};
use std::{collections::HashMap, time::Instant};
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
    let mut lines_parsed = vec![false; input_lines.len()];
    let mut coords = HashMap::new();
    let mut solved_instructions: HashMap<InstructionType, Vec2> = HashMap::new();

    let mut last_round_solved_amount = 0;

    while !coords.contains_key("X") {
        for (line, is_parsed) in input_lines.iter().zip(lines_parsed.iter_mut()) {
            if *is_parsed {
                continue;
            }

            if let Some(si) = solved_instructions.get(&line.clone().into()) {
                dbg!(si);
                let c = match line {
                    LineType::CharAt(c, _) => c,
                    LineType::CharRelativeToChar(c, _, _) => c,
                    LineType::CharBetweenCharAndChar(c, _, _) => c,
                };
                coords.insert(*c, *si);
                *is_parsed = true;
                continue;
            }
            match *line {
                LineType::CharAt(a, vec2) => {
                    coords.insert(a, vec2);
                    *is_parsed = true;
                    solved_instructions.insert(line.clone().into(), vec2);
                }
                LineType::CharRelativeToChar(a, b, vec2) => {
                    if let Some(&base_b) = coords.get(b) {
                        coords.insert(a, base_b + vec2);
                        *is_parsed = true;
                        solved_instructions.insert(line.clone().into(), base_b + vec2);
                    } else if let Some(&base_a) = coords.get(a) {
                        println!("Reverse Found");
                        coords.insert(b, base_a - vec2);
                        *is_parsed = true;
                    }
                }
                LineType::CharBetweenCharAndChar(a, b, c) => {
                    if let Some(&base_b) = coords.get(b)
                        && let Some(&base_c) = coords.get(c)
                    {
                        println!("Between");
                        coords.insert(a, (base_b + base_c) / 2);
                        *is_parsed = true;

                        solved_instructions.insert(line.clone().into(), (base_b + base_c) / 2);
                        let opposite = match InstructionType::from(line.clone()) {
                            InstructionType::Between(a, b) => InstructionType::Between(b, a),
                            _ => panic!("Yieks"),
                        };
                        solved_instructions.insert(opposite, (base_b + base_c) / 2);
                    } else if let Some(base_a) = coords.get(a) {
                        if let Some(base_b) = coords.get(b) {
                            coords.insert(c, (*base_a * 2) - *base_b);
                            *is_parsed = true;
                        } else if let Some(base_c) = coords.get(c) {
                            coords.insert(b, (*base_a * 2) - *base_c);
                            *is_parsed = true;
                        }
                    }
                }
            };
        }

        let solved_amount = lines_parsed.iter().filter(|a| **a).count();
        if last_round_solved_amount == solved_amount {
            for (_a, b) in lines_parsed
                .iter()
                .zip(input_lines.clone())
                .filter(|(a, _b)| !**a)
            {
                println!("{:?}", b);
            }

            println!("TEST MERMAID OUTPUT:");
            println!("flowchart TD");

            for (_a, b) in lines_parsed.iter().zip(input_lines).filter(|(a, _b)| !**a) {
                let o = match b {
                    LineType::CharAt(_, _) => todo!(),
                    LineType::CharRelativeToChar(a, b, vec2) => {
                        format!(
                            "{}{} -->|\"{:?}\"| {}",
                            b,
                            coords
                                .get(b)
                                .map(|_c| format!("(({}))", b))
                                .unwrap_or_default(),
                            vec2,
                            a
                        )
                    }
                    LineType::CharBetweenCharAndChar(a, b, c) => {
                        format!(
                            "{}{} --> {}\n{}{} --> {}",
                            b,
                            coords
                                .get(b)
                                .map(|_c| format!("(({}))", b))
                                .unwrap_or_default(),
                            a,
                            c,
                            coords
                                .get(c)
                                .map(|_c| format!("(({}))", c))
                                .unwrap_or_default(),
                            a
                        )
                    }
                };
                println!("{}", o);
            }
            println!("-------------");

            println!("{:?}", coords);
            panic!("No improvement :(");
        }
        println!("{}", solved_amount);
        last_round_solved_amount = solved_amount
    }

    let c = coords.get("X").unwrap();
    format!("{},{}", c.x, c.y)
}

// Eg gidder ikke å refactorerer Line type til dene instruction type så blir bare litt dobbel
// kode her hehe
#[derive(Debug, Hash, Eq, PartialEq)]
enum InstructionType<'a> {
    At(Vec2),
    Relative(&'a str, Vec2),
    Between(&'a str, &'a str),
}

impl<'a> From<LineType<'a>> for InstructionType<'a> {
    fn from(value: LineType<'a>) -> Self {
        match value {
            LineType::CharAt(_, vec2) => InstructionType::At(vec2),
            LineType::CharRelativeToChar(_, a, vec2) => InstructionType::Relative(a, vec2),
            LineType::CharBetweenCharAndChar(_, a, b) => InstructionType::Between(a, b),
        }
    }
}

#[derive(Debug, Clone)]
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

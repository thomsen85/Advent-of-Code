use itertools::Itertools;
use nom::{
    IResult,
    bytes::complete::tag,
    character::complete::{multispace0, multispace1, newline, space0, space1},
    sequence::{delimited, preceded},
};
use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
    time::Instant,
};
// For number types
use nom::character::complete as cnom;

fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day5.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

#[derive(Debug, Clone, Copy)]
enum Buttons {
    Oct,
    Bksp,
    Mult(i64),
    Div(i64),
    Replace(char, char),
    Append(i64),
}

impl Buttons {
    fn apply(&self, num: i64) -> i64 {
        match self {
            Buttons::Oct => format!("{:o}", num).parse().unwrap(),
            Buttons::Bksp => {
                if num < 10 {
                    0
                } else {
                    num / 10
                }
            }
            Buttons::Mult(val) => num * val,
            Buttons::Div(val) => num / val,
            Buttons::Replace(a, b) => num
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Buttons::Append(val) => num * 10 + val,
        }
    }
}

impl FromStr for Buttons {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Buttons::*;

        let s = s.replace("[", "").replace("]", "");
        match s.as_str() {
            "oct" => Ok(Oct),
            "bksp" => Ok(Bksp),
            _ if s.starts_with("*") => Ok(Mult(s.replace("*", "").parse().unwrap())),
            _ if s.contains("->") => Ok(Replace(
                s.split("->").next().unwrap().chars().next().unwrap(),
                s.split("->").last().unwrap().chars().next().unwrap(),
            )),
            _ if s.starts_with("/") => Ok(Div(s.replace("/", "").parse().unwrap())),
            _ if s.parse::<i64>().is_ok() => Ok(Append(s.parse().unwrap())),
            _ => panic!("{s} is not valid"),
        }
    }
}

struct Node {
    depth: usize,
    val: i64,
}
fn solve(input: &str) -> String {
    let buttons = input
        .split_ascii_whitespace()
        .map(Buttons::from_str)
        .map(Result::unwrap)
        .collect_vec();
    dbg!(&buttons);

    let mut uniqe = HashSet::new();

    let mut queue = VecDeque::from(vec![Node { depth: 0, val: 0 }]);

    while let Some(node) = queue.pop_front() {
        if node.depth >= 3 {
            continue;
        }

        for next_val in buttons.iter().map(|b| b.apply(node.val)) {
            if uniqe.contains(&next_val) {
                continue;
            }

            uniqe.insert(next_val);

            queue.push_back(Node {
                depth: node.depth + 1,
                val: next_val,
            });
        }

        // Check if exist
        // Add
    }

    uniqe.iter().sum::<i64>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve(ti), "4268".to_string());
    }
}

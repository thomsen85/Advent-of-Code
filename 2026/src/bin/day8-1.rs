use nom::{
    IResult,
    bytes::complete::tag,
    character::complete::{alpha1, multispace0, multispace1, newline, space0, space1},
    sequence::{delimited, preceded},
};
use std::time::Instant;
// For number types
use nom::character::complete as cnom;

fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day8.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

#[derive(Debug)]
struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
}
fn solve(input: &str) -> String {
    let p = parse(input).unwrap().1;
    dbg!(&p);

    let mut n = 0;
    let mut copy_len = 1;
    let mut pass_string = p.seed;

    loop {
        let slice = pass_string[n..(n + copy_len)].to_owned();

        n += 1;
        copy_len += 1;

        pass_string.extend(slice.chars().rev());

        if pass_string.len() >= p.password_start + p.password_length {
            break;
        }
    }

    pass_string[(p.password_start - 1)..(p.password_start + p.password_length - 1)].to_owned()
}

fn parse(input: &str) -> IResult<&str, Input> {
    let (input, seed) = preceded(tag("Seed: "), alpha1)(input)?;
    let (input, password_start) = preceded(tag("\nPassword start: "), cnom::u64)(input)?;
    let (input, password_length) = preceded(tag("\nPassword length: "), cnom::u64)(input)?;

    Ok((
        input,
        Input {
            seed: seed.to_owned(),
            password_start: password_start as usize,
            password_length: password_length as usize,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(solve(ti), "dceacbed".to_string());
    }
}

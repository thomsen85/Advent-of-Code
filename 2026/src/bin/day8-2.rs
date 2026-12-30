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
    let mut p = parse(input).unwrap().1;
    p.password_start += 100_000_000_000_000;
    dbg!(&p);
    let seed_len = p.seed.len();

    (p.password_start..(p.password_start + p.password_length))
        .map(|i| get_seed_index(seed_len, i - 1))
        .map(|i| p.seed.chars().nth(i).unwrap())
        .collect::<String>()

    // HVis eg vet ka iterasjon som førte til index, kan eg finne forrige,
    // så er det bare å gjøre det
    // rekursivt til eg kommer til seeden igjen
    //
    // Start index er vell seed_len + 2 * n = seed_len + 2 * n

    // Første: 0
    // 5 = 0 fordi seed_len
    //
    // Andre: 1
    // 6 = 2
    // 7 = 1
    //
    // Tredje: 2
    // 8  = 4
    // 9  = 3
    // 10 = 2
    //
    // Fjerde: 3
    // 11 = 7
    // 12 = 6
    // 13 = 5
    // 14 = 4
    //
    // Femte: base = 4
    // 15 = 9 = 0
    // 16 = 8 = 1
    // 17 = 7 = 2
    // 18 = 6 = 3
    // 19 = 5 = 4 = base + ( numbers_in_group - offset_in_group)
}

fn get_seed_index(seed_len: usize, i: usize) -> usize {
    if i < seed_len {
        return i;
    }

    let base = get_base_iter_from_index(i - seed_len);
    let numbers_in_group = base + 1;
    let base_sum = get_sum(base) + seed_len;

    let offset_in_group = i - base_sum;
    dbg!(
        i,
        seed_len,
        base,
        numbers_in_group,
        base_sum,
        offset_in_group
    );
    get_seed_index(seed_len, base + (numbers_in_group - offset_in_group) - 1)
}

fn get_sum(n: usize) -> usize {
    // Er på toget, har glemt formelen så dette blir den litt scuffed versjonen:
    // fn(n = 3)
    // 1 + 2 + 3 = 6 = 2 * (n + 1)/ 2 = 6
    //
    // fn(4):
    // 1 + 2 + 3 + 4 = 10 = 4 * (2.5)
    //
    // fn(5):
    // 1 + 2 + 3 + 4 + 5 = 3 * 5
    //
    // fn (6)
    // 21 = 3 * 7
    //
    // sum(n )
    // Ah de funke vis du bruker floats
    let n = n as f64;
    let sum = n * ((n + 1.) / 2.);
    sum.round() as usize
}

fn get_base_iter_from_index(sum: usize) -> usize {
    // sum = n * ((n+1) / 2)
    // 2 * sum = n * (n+1)
    // n^2 + n = 2 * sum
    // n^2 + n + 1/4 = 2 * sum + 1/4
    // (n + 1/2)^2 = 2 * sum + 1/4
    // n = sqrt(2 * sum + 1/4) - 1/2

    let sum = sum as f64;

    let n = (2. * sum + 0.25).sqrt() - 0.5;

    n as usize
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
        assert_eq!(solve(ti), "edebcaac".to_string());
    }
}

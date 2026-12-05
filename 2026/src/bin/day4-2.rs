use std::{collections::VecDeque, time::Instant};
fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day4.txt").trim());
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn is_valid_seq(seq: &str, pattern: &str) -> bool {
    pattern
        .chars()
        .cycle()
        .zip(seq.chars())
        .all(|(p, s)| s == '?' || s == p)
}

fn get_candidates(pattern: &str, next_char: char) -> Vec<String> {
    const ALL_CHARS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    if next_char == '?' {
        ALL_CHARS
            .map(|possible| pattern.to_string() + &possible.to_string())
            .to_vec()
    } else {
        vec![pattern.to_string() + &next_char.to_string()]
    }
}

fn solve(input: &str) -> String {
    let mut sum = 0;
    let input = input.replace("\n", "");
    for sequence in input.lines() {
        let mut patterns = VecDeque::from(get_candidates("", sequence.chars().next().unwrap()));
        while let Some(pattern) = patterns.pop_front() {
            println!("{}", pattern.len());
            // dbg!(sequence, &pattern);
            if is_valid_seq(sequence, &pattern) {
                sum += dbg!(pattern.to_string()).len();
                break;
            }
            patterns.extend(get_candidates(
                &pattern,
                sequence.chars().nth(pattern.len()).unwrap(),
            ));
        }
    }
    sum.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_1() {
    //     let ti = "o??v???y";
    //     assert_eq!(solve(ti), "5".to_string());
    // }
    //
    // #[test]
    // fn test_2() {
    //     let ti = "??bg?v??";
    //     assert_eq!(solve(ti), "4".to_string());
    // }
    //
    // #[test]
    // fn test_3() {
    //     let ti = "rgbrgbrgbr";
    //     assert_eq!(solve(ti), "3".to_string());
    // }
    //
    #[test]
    fn test_is_valid_seq_1() {
        assert!(is_valid_seq("??bg?v??", "bvbg"))
    }

    #[test]
    fn test_is_valid_seq_2() {
        assert!(is_valid_seq("b?", "b"))
    }
}

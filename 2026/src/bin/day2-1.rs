use std::time::Instant;

use indicatif::ProgressIterator;
use itertools::Itertools;
fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day2.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn solve(input: &str) -> String {
    let sequence = "roygbv";

    let program = input.trim().chars().collect_vec();

    let mut position = 0;

    for waypoint in program.into_iter().progress() {
        position += 1;
        dbg!(waypoint);
        while sequence.chars().cycle().nth(position).unwrap() != waypoint {
            position += 1;
        }
    }

    position.to_string()
}

mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "roygbv";
        assert_eq!(solve(ti), "11".to_string());
    }

    #[test]
    fn test_2() {
        let ti = "vbgyor";
        assert_eq!(solve(ti), "30".to_string());
    }

    #[test]
    fn test_3() {
        let ti = "vvvvvv";
        assert_eq!(solve(ti), "35".to_string());
    }
}

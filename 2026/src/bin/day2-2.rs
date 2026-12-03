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
    let program = input.trim().chars().collect_vec();

    let mut bins = program.iter().counts();

    let mut position = 0;

    // TIME FOR GREED

    loop {
        let best_char = bins
            .iter()
            .filter(|b| *b.1 > 0)
            .map(|bin| (bin, distance_to_next(position, **bin.0)))
            .max_by_key(|(_bin, score)| *score)
            .unwrap();

        position += best_char.1;

        *bins.get_mut(*best_char.0.0).unwrap() -= 1;

        if bins.iter().all(|b| *b.1 == 0) {
            break;
        }
    }

    position.to_string()
}

fn distance_to_next(pos: usize, next: char) -> usize {
    let sequence = "roygbv";

    let mut p = 0;

    loop {
        p += 1;
        if sequence.chars().cycle().nth(pos + p).unwrap() == next {
            break;
        }
    }
    p
}

mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "rybryb";
        assert_eq!(solve(ti), "32".to_string());
    }

    #[test]
    fn test_2() {
        let ti = "vrvbvg";
        assert_eq!(solve(ti), "33".to_string());
    }

    #[test]
    fn test_3() {
        let ti = "roygbvroygbvroygbv";
        assert_eq!(solve(ti), "103".to_string());
    }
}

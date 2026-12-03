use common::strings::string_to_t_vec;
use itertools::Itertools;
use std::{collections::HashMap, time::Instant};

fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day1.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn solve(input: &str) -> String {
    let list = string_to_t_vec::<i64>(input);

    let mut bins = HashMap::new();
    for number in &list {
        let bin = bins.entry(number).or_insert(1);
        *bin += 1;
    }

    bins.into_iter()
        .sorted_by_key(|&(_bin_name, bin_amount)| bin_amount)
        .rev()
        .take(3)
        .map(|(bin_name, _bin_amount)| bin_name)
        .product::<i64>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(solve(ti), "186276".to_string());
    }
}

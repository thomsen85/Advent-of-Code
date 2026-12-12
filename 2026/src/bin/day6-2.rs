use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::Instant,
};

use itertools::Itertools;
use num::abs;

fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day6.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn solve(input: &str) -> String {
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        let (from, to) = line.split_once("-").unwrap();
        let to = to
            .split(",")
            .map(|s| s.parse::<u32>().unwrap())
            .collect_vec();
        let from = from.parse::<u32>().unwrap();
        connections.entry(from).or_default().extend(to.clone());
        for t in to {
            connections.entry(t).or_default().insert(from);
        }
    }

    let mut queue = VecDeque::from([(2026, 0)]);

    let mut distances_to = HashMap::new();
    distances_to.insert(2026, 0);
    while let Some((n, d)) = queue.pop_front() {
        for edge in connections.get(&n).unwrap() {
            if distances_to.contains_key(edge) {
                continue;
            }

            distances_to.insert(*edge, d + 1);
            queue.push_back((*edge, d + 1));
        }
    }
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    let known_pos = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let min = (0..200i32)
        .flat_map(|x| (0..200i32).map(move |y| (x, y)))
        .filter(|(x, y)| {
            known_pos.iter().all(|(id, (x_p, y_p))| {
                (x - x_p).abs() + (y - y_p).abs() == *distances_to.get(id).unwrap()
            })
        })
        .collect_vec();

    dbg!(min);
    "".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(solve(ti), "6".to_string());
    }
}

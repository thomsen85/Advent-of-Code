use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::Instant,
};

use itertools::Itertools;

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

    let corners = connections
        .iter()
        .filter(|node| node.1.len() == 2)
        .map(|a| *a.0)
        .collect_vec();

    let mut queue = VecDeque::from(corners.clone());
    let mut visited = HashSet::new();
    visited.extend(corners);

    let mut last = None;
    while let Some(n) = queue.pop_front() {
        for edge in connections.get(&n).unwrap() {
            if visited.contains(edge) {
                continue;
            }

            visited.insert(*edge);
            queue.push_back(*edge);
        }
        last = Some(n);
    }

    last.unwrap().to_string()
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

use std::time::Instant;

use common::strings::string_to_char_grid;

fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day3.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn solve(input: &str) -> String {
    let grid = string_to_char_grid(input);

    assert_eq!(grid.len(), grid[0].len());

    let mut count = 0;
    for row_i in 0..grid.len() {
        for col_i in 0..grid[0].len() {
            let mut square_size_check = 1;
            loop {
                if square_size_check + row_i >= grid.len()
                    || square_size_check + col_i >= grid[0].len()
                {
                    break;
                }

                if grid[row_i][col_i] == '#'
                    && grid[row_i + square_size_check][col_i] == '#'
                    && grid[row_i][col_i + square_size_check] == '#'
                    && grid[row_i + square_size_check][col_i + square_size_check] == '#'
                {
                    count += 1
                }
                square_size_check += 1
            }
        }
    }

    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(solve(ti), "5".to_string());
    }

    #[test]
    fn test_2() {
        let ti = "#####
#####
#####
#####
#####";
        assert_eq!(solve(ti), "30".to_string());
    }
}

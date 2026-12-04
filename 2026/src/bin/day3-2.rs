use std::time::Instant;

use common::strings::string_to_char_grid;
use indicatif::ProgressIterator;

fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day3.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn get(grid: &Vec<Vec<char>>, row_i: i32, col_i: i32) -> Option<char> {
    if row_i.is_negative() || col_i.is_negative() {
        return None;
    }
    grid.get(row_i as usize)
        .and_then(|row| row.get(col_i as usize).copied())
}

fn solve(input: &str) -> String {
    let grid = string_to_char_grid(input);

    assert_eq!(grid.len(), grid[0].len());

    let mut count = 0;
    for row_i in (0..grid.len() as i32).progress() {
        for col_i in 0..grid[0].len() as i32 {
            let mut square_size_check = 1;
            loop {
                if square_size_check + row_i >= grid.len() as i32 * 2
                    || square_size_check + col_i >= grid[0].len() as i32 * 2
                {
                    break;
                }

                for rotation_offset in 0..square_size_check {
                    let pos = [
                        // orign
                        get(&grid, row_i, col_i),
                        // Bottom left
                        get(
                            &grid,
                            row_i + square_size_check - rotation_offset,
                            col_i - rotation_offset,
                        ),
                        // Top right
                        get(
                            &grid,
                            row_i + rotation_offset,
                            col_i + square_size_check - rotation_offset,
                        ),
                        // Bottom right
                        get(
                            &grid,
                            row_i + square_size_check,
                            col_i + square_size_check - rotation_offset - rotation_offset,
                        ),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>();

                    if pos.len() == 4 && pos.into_iter().all(|c| c == '#') {
                        count += 1
                    }
                }

                square_size_check += 1

                // Also check all 0-90 deg clockwise orientations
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
        assert_eq!(solve(ti), "6".to_string());
    }

    #[test]
    fn test_2() {
        let ti = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(solve(ti), "5".to_string());
    }

    #[test]
    fn test_3() {
        let ti = ".#...
....#
.....
#....
...#.";
        assert_eq!(solve(ti), "1".to_string());
    }

    #[test]
    fn test_4() {
        let ti = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(solve(ti), "196".to_string());
    }
}

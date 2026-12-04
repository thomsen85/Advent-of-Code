use std::time::Instant;

use common::strings::string_to_char_grid;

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

fn getxy(grid: &Vec<Vec<char>>, x: f32, y: f32) -> Option<char> {
    let row_i = -y as i32;
    let col_i = x as i32;

    get(grid, row_i, col_i)
}

fn solve(input: &str) -> String {
    let grid = string_to_char_grid(input);

    assert_eq!(grid.len(), grid[0].len());

    let mut count = 0;
    for row_i in 0..grid.len() as i32 {
        for col_i in 0..grid[0].len() as i32 {
            let mut square_size_check = 1;
            loop {
                if square_size_check + row_i >= grid.len() as i32 * 2
                    || square_size_check + col_i >= grid[0].len() as i32 * 2
                {
                    break;
                }

                for rotation_offset in 0..square_size_check {
                    let x_origin = col_i as f32;
                    let y_origin = -row_i as f32;

                    let x_offset;
                    let y_offset;
                    if rotation_offset > square_size_check / 2 {
                        // after 45 deg
                        //        0 1 2 3 4   5 6 7
                        // s = 9, 0 1 2 3 4 | 3 2 1

                        x_offset = square_size_check as f32 - rotation_offset as f32 - 1.;
                        dbg!(x_offset);
                        y_offset = (square_size_check.pow(2) as f32 - x_offset.powi(2)).sqrt()
                    } else {
                        // before 45 deg

                        y_offset = rotation_offset as f32;
                        x_offset = (square_size_check.pow(2) as f32 - y_offset.powi(2)).sqrt()
                    }

                    // When we are up until 45 deg, aka half rotation offiset than y is going to
                    // move. after that, x is the one that moves one at a tim

                    println!("{row_i} {col_i} {square_size_check} {rotation_offset}");
                    println!("Origins: {x_origin}, {y_origin}");
                    println!("{x_offset}, {y_offset}");
                    let pos = [
                        // orign
                        getxy(&grid, x_origin, y_origin),
                        // Top right
                        getxy(&grid, x_origin + x_offset, y_origin - y_offset),
                        // Bottom left
                        getxy(&grid, x_origin - y_offset, y_origin - x_origin),
                        // Bottom right
                        getxy(
                            &grid,
                            x_origin + x_offset - y_offset,
                            y_origin + x_offset + y_offset,
                        ),
                    ];

                    println!(
                        "{}",
                        pos.map(|c| c.map(|c| c.to_string()).unwrap_or('X'.to_string()))
                            .join(" ")
                    );

                    let f_pos = pos.into_iter().flatten().collect::<Vec<_>>();

                    if f_pos.len() == 4 && f_pos.into_iter().all(|c| c == '#') {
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

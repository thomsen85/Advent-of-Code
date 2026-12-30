use std::{str::FromStr, time::Instant};

// | takes 2 microseconds to print.
// - takes 3 microseconds to print.
// F takes 5 microseconds to print.
// 7 takes 7 microseconds to print.
// L takes 11 microseconds to print.
// J takes 13 microseconds to print.

#[derive(Debug, Clone, Copy)]
enum Tile {
    Obstruction,
    Damage,
    VerticalTrace,
    HorizontalTrace,
    DownRightTrace,
    DownLeftTrace,
    TopRightTrace,
    TopLeftTrace,
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        use Tile::*;
        match value {
            '#' => Obstruction,
            '.' => Damage,
            '|' => VerticalTrace,
            '-' => HorizontalTrace,
            'F' => DownRightTrace,
            '7' => DownLeftTrace,
            'L' => TopRightTrace,
            'J' => TopLeftTrace,

            _ => panic!("Unexpectect char {} met", value),
        }
    }
}

impl Tile {
    fn print_time(&self) -> usize {
        match self {
            Tile::Obstruction => 0,
            Tile::Damage => 0,
            Tile::VerticalTrace => 2,
            Tile::HorizontalTrace => 3,
            Tile::DownRightTrace => 5,
            Tile::DownLeftTrace => 7,
            Tile::TopRightTrace => 11,
            Tile::TopLeftTrace => 13,
        }
    }
}

struct Board {
    board: Vec<Vec<Tile>>,
}

impl Board {
    fn solve(&mut self) {
        loop {
            if self.contains_damaged_tiles() {
                break;
            }
            for row_i in 0..self.board.len() {
                for col_i in 0..self.board[0].len() {
                    todo!()
                }
            }
        }
    }

    fn get_tile(&self, row_i: usize, col_i: usize) -> Tile {
        *self
            .board
            .get(row_i)
            .and_then(|row| row.get(col_i))
            .unwrap_or(&Tile::Obstruction)
    }

    fn contains_damaged_tiles(&self) -> bool {
        self.board
            .iter()
            .flatten()
            .any(|a| matches!(a, Tile::Damage))
    }
}
impl FromStr for Board {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Board {
            board: s
                .lines()
                .map(|line| line.chars().map(Tile::from).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
        })
    }
}
fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day9.txt"));
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn solve(input: &str) -> String {
    let board: Board = input.parse().unwrap();

    " ".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "...#..
......
F...F.
L..7..
......
...#..";
        assert_eq!(solve(ti), "290521".to_string());
    }

    #[test]
    fn test_1() {
        let ti = "F-7
|#|
L-J";
        assert_eq!(solve(ti), "50104".to_string());
    }

    #[test]
    fn test_1() {
        let ti = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";
        assert_eq!(solve(ti), "1853455".to_string());
    }
}

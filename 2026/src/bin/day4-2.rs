use std::time::Instant;
fn main() {
    let now = Instant::now();
    let res = solve(include_str!("../../inputs/day4.txt").trim());
    let elapsed = now.elapsed();
    dbg!(res);
    println!("Time used {elapsed:?}");
}

fn solve(input: &str) -> String {
    let input = input.replace("\n", "");
    let input = input.as_bytes();
    for patttern_length in 1..input.len() {
        let possible_pattern = &input[..patttern_length];

        let mut wildcards = vec![None; patttern_length];

        let mut is_valid = true;
        for p in 0..input.len() {
            if input[p] == b'?' {
                continue;
            }
            let p_mod = p % patttern_length;

            if possible_pattern[p_mod] == b'?' {
                if let Some(already_assined_char) = wildcards[p_mod] {
                    if already_assined_char != input[p] {
                        is_valid = false;
                        break;
                    }
                } else {
                    wildcards[p_mod] = Some(input[p])
                }
            } else {
                let must_match = possible_pattern[p_mod];
                if input[p] != must_match {
                    is_valid = false;
                    break;
                }
            }
        }

        if is_valid {
            return patttern_length.to_string();
        }
    }
    "no ans".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let ti = "o??v???y";
        assert_eq!(solve(ti), "5".to_string());
    }

    #[test]
    fn test_2() {
        let ti = "??bg?v??";
        assert_eq!(solve(ti), "4".to_string());
    }

    #[test]
    fn test_3() {
        let ti = "rgbrgbrgbr";
        assert_eq!(solve(ti), "3".to_string());
    }

    #[test]
    fn test_4() {
        let ti = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(solve(ti), "16");
    }
}

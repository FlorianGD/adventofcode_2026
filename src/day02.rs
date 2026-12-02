use rustc_hash::{FxBuildHasher, FxHashMap as HashMap};
use std::sync::LazyLock;

type Input = Vec<usize>;

// Placeholder for index 0, and we put 'r' at index 6 so part 2 is easier
const PATTERN_STR: &'static str = "_oygbvr";
static PATTERN: LazyLock<HashMap<char, usize>> =
    LazyLock::new(|| PATTERN_STR.char_indices().map(|(k, v)| (v, k)).collect());

pub fn parse_input(input: &str) -> Input {
    input.trim_end().chars().map(|c| PATTERN[&c]).collect()
}

pub fn part1(input: Input) -> usize {
    let mut pos = 0;
    let mut num_circles = 0;
    for next_move in input {
        if next_move <= pos {
            num_circles += 1;
        }
        pos = next_move;
    }
    pos + num_circles * 6
}

pub fn part2(mut input: Input) -> usize {
    input.sort_unstable();
    input.reverse();
    part1(input)
}

pub fn part2_itertools(input: Input) -> usize {
    use itertools::Itertools;
    let counts: HashMap<&usize, usize> = input.iter().counts_with_hasher(FxBuildHasher);
    let mut result = 0;
    let mut prev_pos = 6;
    for i in (1..=6).rev() {
        if let Some(num_cycles) = counts.get(&i) {
            result += 6 + i - prev_pos;
            result += (num_cycles - 1) * 6;
            prev_pos = i;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;

    const INPUT: &str = "obbvb\n";

    #[test]
    fn test_parse_input() {
        let parsed = parse_input(INPUT);
        check!(parsed == vec![1, 4, 4, 5, 4]);
    }

    #[test]
    fn test_part1() {
        for (input, result) in [(INPUT, 16), ("roybv", 11), ("vbgyor", 30), ("vvvvvv", 35)] {
            check!(part1(parse_input(input)) == result);
        }
    }

    #[test]
    fn test_part2() {
        for (input, result) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            check!(part2(parse_input(input)) == result);
        }
    }

    #[test]
    fn test_part2_2() {
        for (input, result) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            check!(part2_itertools(parse_input(input)) == result);
        }
    }
}

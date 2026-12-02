use itertools::Itertools;
use rustc_hash::FxHashMap as HashMap;

type Input = HashMap<usize, usize>;

pub fn parse_input(input: &str) -> Input {
    let mut counter: HashMap<usize, usize> = HashMap::default();
    let values = input.lines().map(|l| l.parse().unwrap());
    for v in values {
        *counter.entry(v).or_default() += 1;
    }
    counter
}

pub fn parse_input_itertools(input: &str) -> Input {
    use itertools::Itertools;
    input
        .lines()
        .map(|l| l.parse().unwrap())
        .counts_with_hasher(rustc_hash::FxBuildHasher)
}

pub fn part1(counter: Input) -> usize {
    counter
        .iter()
        .sorted_unstable_by(|(_, v1), (_, v2)| v2.cmp(v1)) // v2 before v1 for descending order
        .take(3)
        .fold(1, |acc, (&k, _)| acc * k)
}

pub fn part2(counter: Input) -> usize {
    counter
        .iter()
        .sorted_unstable_by_key(|(_, v1)| **v1)
        .take(3)
        .fold(1, |acc, (&k, _)| acc * k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;
    use indoc::indoc;

    const INPUT: &str = indoc! {
        "57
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
        76"
    };

    #[test]
    fn test_part1() {
        let parsed = parse_input(INPUT);
        check!(part1(parsed) == 186276);
    }

    #[test]
    fn test_part2() {
        let parsed = parse_input(INPUT);
        check!(part2(parsed) == 193050);
    }
}

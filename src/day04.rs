use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

// type Input = Vec<(String, HashMap<char, Vec<usize>>)>;
type Input = Vec<String>;

pub fn parse_input(input: &str) -> Input {
    input.lines().map(|line| line.to_owned()).collect()
}

pub fn part1(input: Input) -> usize {
    input
        .iter()
        .map(|line| {
            let res = check_line(line);
            res
        })
        .sum()
}

fn check_line(line: &str) -> usize {
    let line = line.trim_end_matches('?');
    let mut indices: HashMap<char, Vec<usize>> = HashMap::default();
    line.chars()
        .enumerate()
        .filter(|(_, c)| *c != '?')
        .for_each(|(i, c)| {
            indices.entry(c).or_insert(vec![]).push(i);
        });
    let length = indices.len();
    if length <= 1 {
        return 1;
    }
    let res = check_conflicts(&indices, length);
    res
}

fn check_conflicts(indices: &HashMap<char, Vec<usize>>, length: usize) -> usize {
    // with this length, can we fit the actual positions?
    let mut hm = HashSet::default();
    for v in indices.values() {
        let new_values: HashSet<_> = v.iter().map(|x| x % length).collect();

        if !new_values.intersection(&hm).collect::<Vec<_>>().is_empty() {
            // this does not work at this length, try again
            return check_conflicts(indices, length + 1);
        }
        hm.extend(new_values);
    }
    // no conflicts, this is the smallest length possible
    length
}

pub fn part2(input: Input) -> usize {
    let one_line: String = input
        .into_iter()
        .reduce(|acc, l| format!("{acc}{l}"))
        .unwrap();
    check_line(&one_line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;
    use indoc::indoc;

    const INPUT: &str = indoc! {
        "rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???"
    };

    #[test]
    fn test_check_line() {
        for (pattern, value) in [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("??", 1),
            ("r?v?v??v", 3),
            ("b?r?b??b", 3),
            ("rorov", 5),
        ] {
            check!(check_line(&pattern) == value);
        }
    }

    #[test]
    fn test_part1() {
        let parsed = parse_input(INPUT);
        check!(part1(parsed) == 16);
    }

    #[test]
    fn test_part2() {
        let parsed = parse_input(indoc! {
            "rro??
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
            ?r??v?r"
        });
        check!(part2(parsed) == 16);
    }
}

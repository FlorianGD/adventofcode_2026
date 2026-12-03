use num::Complex;
use rustc_hash::FxHashSet;

type Pos = Complex<isize>;

pub struct Grid {
    grid: FxHashSet<Pos>,
    width: isize,
    height: isize,
}

pub fn parse_input(input: &str) -> Grid {
    let mut width = 0;
    let mut height = 0;
    let mut grid = FxHashSet::default();
    for (j, line) in input.lines().enumerate() {
        for (i, char) in line.chars().enumerate() {
            if char == '#' {
                grid.insert(Complex::new(i as isize, j as isize));
            }
            width = i;
        }
        height = j;
    }
    Grid {
        grid,
        width: width as isize,
        height: height as isize,
    }
}

fn check_square(pos: &Pos, size: isize, grid: &Grid) -> usize {
    (grid.grid.contains(&(pos + Complex::new(size, 0)))
        && grid.grid.contains(&(pos + Complex::new(0, size)))
        && grid.grid.contains(&(pos + Complex::new(size, size))))
    .into()
}

pub fn part1(grid: Grid) -> usize {
    let mut num_squares = 0;
    for pos in &grid.grid {
        let remaining_sizes = (grid.width - pos.re).min(grid.height - pos.im);
        for size in 1..=remaining_sizes {
            num_squares += check_square(pos, size, &grid);
        }
    }
    num_squares
}

fn num_rotated_square(pos: &Pos, size: isize, grid: &Grid) -> usize {
    (0..size)
        .filter(|&i| {
            let vec = Pos::new(size - i, i);
            let rot = Pos::new(0, 1);
            grid.grid.contains(&(pos + vec))
                && grid.grid.contains(&(pos + vec * rot))
                && grid.grid.contains(&(pos + vec + vec * rot))
        })
        .count()
}

pub fn part2(grid: Grid) -> usize {
    let mut num_squares = 0;
    for pos in &grid.grid {
        let remaining_sizes = (grid.width - pos.re).max(grid.height - pos.im);
        for size in 1..=remaining_sizes {
            num_squares += num_rotated_square(pos, size, &grid);
        }
    }
    num_squares
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;
    use indoc::indoc;

    const INPUT: &str = indoc! {
        "#...#
        .....
        .....
        .....
        #...#"
    };

    #[test]
    fn test_parse_input() {
        let grid = parse_input(INPUT);
        check!(grid.width == 4);
        check!(grid.height == 4);
        check!(grid.grid.contains(&Complex::new(0, 0)));
        check!(grid.grid.contains(&Complex::new(4, 0)));
        check!(grid.grid.len() == 4);
    }

    #[test]
    fn test_part1() {
        let grid = parse_input(INPUT);
        check!(part1(grid) == 1);
    }

    #[test]
    fn test_part2() {
        let grid = parse_input(INPUT);
        check!(part2(grid) == 1);

        let grid2 = parse_input(indoc! {
            ".#...
            ....#
            .....
            #....
            ...#."
        });
        check!(part2(grid2) == 1);

        let grid3 = parse_input(indoc! {
            "..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#.."
        });
        check!(part2(grid3) == 6);
    }
}

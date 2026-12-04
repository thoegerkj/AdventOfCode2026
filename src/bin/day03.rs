fn put_in_grid(_input: &str) -> (Vec<Vec<char>>, usize, usize) {
    let n = _input.lines().next().unwrap().len();
    let m = _input.lines().count();
    let mut grid = Vec::new();
    for line in _input.lines() {
        let mut row = Vec::new();
        for c in line.chars() {
            row.push(c);
        }
        grid.push(row);
    }
    (grid, n, m)
}
fn part1(_input: &str) -> u64 {
    let (grid, n, m) = put_in_grid(_input);
    let mut res = 0;
    for i in 0..n {
        for j in 0..m {
            res += squares(&grid, i, j, n, m);
        }
    }

    fn squares (grid: &Vec<Vec<char>>, i: usize, j: usize, n: usize, m: usize) -> u64 {
        let min = if (n-i)<(m-j) {n-i} else {m-j};
        let mut res = 0;
        for k in 1..min {
            if grid[i][j] == '#' && 
               grid[i][j+k] == '#' && 
               grid[i+k][j] == '#' && 
               grid[i+k][j+k] == '#' 
            {res += 1;} 
        }
        res
    }
    res
}

fn part2(_input: &str) -> u64 {
    let (grid, n, m) = put_in_grid(_input);

    println!("{}: n = {}, m = {}", _input, n, m);
    println!();
    let mut res = 0;
    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == '#' {
                res += squares(&grid, i, j, n, m);
            }
            print!("{}", grid[i][j]);
        }
        println!();
    }

    fn squares (grid: &Vec<Vec<char>>, i: usize, j: usize, n: usize, m: usize) -> u64 {
        let mut res = 0;
        for k in 1..n {
            for l in 0..m {
                if l <= j && (j+k) < m && (i+l+k)<n &&
                   grid[i][j] == '#' && 
                   grid[i+l][j+k] == '#' && 
                   grid[i+k][j-l] == '#' && 
                   grid[i+k+l][j+k-l] == '#' 
                {res += 1;} 
            }
        }
        res
    }
    res
}

fn main() {
    let input = std::fs::read_to_string("inputs/day03.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONESQ1: &str = 
"#...#
.....
.....
.....
#...#";
    const ONESQ2: &str = 
".#..#
.....
.....
.#..#
.....";
    const ONESQ3: &str = 
".....
.....
.##..
.##..
.....";
    const ONESQ4: &str = 
"#.###
.##.#
##.##
.#.#.
.##.#";

    const TWOSQ5: &str = 
"#..#
.##.
.##.
#..#";
    const TWOSQ6: &str = 
"#...#
.....
..#.#
.....
#.#.#";
    const TWOSQ7: &str = 
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    const TWOSQ8: &str = 
".##..
.##.#
.....
#.##.
..##.";
    
    const FIVESQ9: &str = 
"#.#.#
.....
#.#.#
.....
#.#.#";
    const THIRTYSQ10: &str = 
"#####
#####
#####
#####
#####";

    const ONESQ11: &str = 
"#...#
.....
.....
.....
#...#";
    const ONESQ12: &str = 
".#...
....#
.....
#....
...#.";
    const ONESQ13: &str = 
".#...
....#
.....
#....
...#.";
    const ONESQ14: &str = 
"....#..
.......
#......
.......
......#
.......
..#....";

    const SIXSQ15: &str = 
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    const SIXSQ16: &str = 
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const FIVESQ17: &str = 
"#.###
.##.#
##.##
.#.#.
.##.#";
    const HUNDRED96SQ18: &str = 
"#######
#######
#######
#######
#######
#######
#######";


    #[test]
    fn example1() {
        assert_eq!(part1(ONESQ1), 1);
    }
    #[test]
    fn example2() {
        assert_eq!(part1(ONESQ2), 1);
    }
    #[test]
    fn example3() {
        assert_eq!(part1(ONESQ3), 1);
    }
    #[test]
    fn example4() {
        assert_eq!(part1(ONESQ4), 1);
    }
    #[test]
    fn example5() {
        assert_eq!(part1(TWOSQ5), 2);
    }
    #[test]
    fn example6() {
        assert_eq!(part1(TWOSQ6), 2);
    }
    #[test]
    fn example7() {
        assert_eq!(part1(TWOSQ7), 2);
    }
    #[test]
    fn example8() {
        assert_eq!(part1(TWOSQ8), 2);
    }
    #[test]
    fn example9() {
        assert_eq!(part1(FIVESQ9), 5);
    }
    #[test]
    fn example10() {
        assert_eq!(part1(THIRTYSQ10), 30);
    }

    #[test]
    fn example11() {
        assert_eq!(part2(ONESQ11), 1);
    }
    #[test]
    fn example12() {
        assert_eq!(part2(ONESQ12), 1);
    }
    #[test]
    fn example13() {
        assert_eq!(part2(ONESQ13), 1);
    }
    #[test]
    fn example14() {
        assert_eq!(part2(ONESQ14), 1);
    }
    #[test]
    fn example15() {
        assert_eq!(part2(SIXSQ15), 6);
    }
    #[test]
    fn example16() {
        assert_eq!(part2(SIXSQ16), 6);
    }
    #[test]
    fn example17() {
        assert_eq!(part2(FIVESQ17), 5);
    }
    #[test]
    fn example18() {
        assert_eq!(part2(HUNDRED96SQ18), 196);
    }
}

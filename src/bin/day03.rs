fn put_in_grid(_input: &str) -> (Vec<Vec<char>>, usize, usize) {
    let n = _input.lines().next().unwrap().len();
    let m = _input.lines().count();
    println!("{}: n = {}, m = {}", _input, n, m);
    let mut grid = Vec::new();
    for line in _input.lines() {
        let mut row = Vec::new();
        for c in line.chars() {
            row.push(c);
        }
        grid.push(row);
    }
    println!();
    (grid, n, m)
}
fn part1(_input: &str) -> u64 {
    let (grid, n, m) = put_in_grid(_input);
    let mut res = 0;
    for i in 0..n {
        for j in 0..m {
            res += squares(&grid, i, j, n, m);
            print!("{}", grid[i][j]);
        }
        println!();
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
    todo!()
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
    #[ignore = "enable once part 2 is unlocked"]
    fn example11() {
        assert_eq!(part2(ONESQ1), 0);
    }
}

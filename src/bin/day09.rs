fn pass(input: &[Vec<char>]) -> Vec<Vec<char>> {
    let mut res: Vec<Vec<char>> = Vec::new();
    for l in input.iter() {
        res.push(l.to_vec());
    }

    for (i, l) in input.iter().enumerate() {
        for (j, c) in  l.iter().enumerate() {
            if *c == '#' {continue;}

            let up = input[i-1][j] == '.' || input[i-1][j] == '|' || input[i-1][j] == 'F' || input[i-1][j] == '7';
            let down = input[i+1][j] == '.' || input[i+1][j] == '|' || input[i+1][j] == 'L' || input[i+1][j] == 'J';
            let left = input[i][j-1] == '.' || input[i][j-1] == '-' || input[i][j-1] == 'F' || input[i][j-1] == 'L';
            let right = input[i][j+1] == '.' || input[i][j+1] == '-' || input[i][j+1] == '7' || input[i][j+1] == 'J';

            if up && down && !left && !right {
                res[i][j] = '|';
            }
            if !up && !down && left && right {
                res[i][j] = '-';
            }
            if !up && down && !left && right {
                res[i][j] = 'F';
            }
            if !up && down && left && !right {
                res[i][j] = '7';
            }
            if up && !down && !left && right {
                res[i][j] = 'L';
            }
            if up && !down && left && !right {
                res[i][j] = 'J';
            }

            let mustbeup = input[i-1][j] == '|' || input[i-1][j] == 'F' || input[i-1][j] == '7';
            let mustbedown = input[i+1][j] == '|' || input[i+1][j] == 'L' || input[i+1][j] == 'J';
            let mustbeleft = input[i][j-1] == '-' || input[i][j-1] == 'F' || input[i][j-1] == 'L';
            let mustberight = input[i][j+1] == '-' || input[i][j+1] == '7' || input[i][j+1] == 'J';
            if mustbeup && mustbedown {
                res[i][j] = '|';
            }
            if mustbeleft && mustberight {
                res[i][j] = '-';
            }
            if mustbedown && mustberight {
                res[i][j] = 'F';
            }
            if mustbeleft && mustbedown {
                res[i][j] = '7';
            }
            if mustbeup && mustberight {
                res[i][j] = 'L';
            }
            if mustbeup && mustbeleft {
                res[i][j] = 'J';
            }
        }
    }
    res
}

fn extend(input: &str) -> Vec<Vec<char>> {
    let mut grid: Vec<Vec<char>> = Vec::new();
    let firstrow = vec!['#'; input.lines().next().unwrap().len() +2];
    grid.push(firstrow);
    for l in input.lines() {
        let mut row = Vec::new();
        row.push('#');
        for c in l.chars() {
            row.push(c);
        }
        row.push('#');
        grid.push(row);
    }
    let lastrow = vec!['#'; input.lines().next().unwrap().len() +2];
    grid.push(lastrow);

    
    let mut newgrid = pass(&grid);
    while count(&newgrid) != count(&grid) {
        grid = newgrid;
        newgrid = pass(&grid);
    }
    newgrid
}

fn count(grid: &[Vec<char>]) -> u64 {
    let mut res: u64 = 0;
    for (i, l) in grid.iter().enumerate() {
        for (j, c) in l.iter().enumerate() {
            if *c == '#' {continue;}
            let posfactor: u64 = (1 + (i-1) + 1000*(j-1)) as u64;
            if *c == '|' {
                res += posfactor * 2;
            } else if *c == '-' {
                res += posfactor * 3;
            } else if *c == 'F' {
                res += posfactor * 5;
            } else if *c == '7' {
                res += posfactor * 7;
            } else if *c == 'L' {
                res += posfactor * 11;
            } else if *c == 'J' {
                res += posfactor * 13;
            }
        }
    }
    res
}

fn print_grid(grid: &[Vec<char>]) {
    for l in grid.iter() {
        for c in l.iter() {
            print!("{c}")
        }
        println!()
    }

}

fn part1(input: &str) -> u64 {
    let grid = extend(input);
    print_grid(&grid);
    count(&grid)
}

fn part2(_input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day09.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = 
"...#..
......
F...F.
L..7..
......
...#..";
    const EXAMPLE2: &str = 
"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE1), 290521);
    }
    #[test]
    fn example2() {
        assert_eq!(part1(EXAMPLE2), 1853455);
    }

    #[test]
    #[ignore = "enable once part 2 is unlocked"]
    fn example3() {
        assert_eq!(part2(EXAMPLE1), 0);
    }
}
